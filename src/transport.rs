//! The HTTP transport: headers, retries, multipart bodies and server-sent events.

use std::pin::Pin;
use std::time::Duration;

use bytes::Bytes;
use futures_util::stream::{self, Stream, StreamExt};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, RETRY_AFTER};
use reqwest::multipart::{Form, Part};
use reqwest::{Method, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::ClientConfig;
use crate::error::{ApiError, Error, Result};
use crate::request::{Body, Multipart, Request, Verb};
use crate::sse::SseParser;

/// A stream of decoded server-sent events.
pub type ApiStream<T> = Pin<Box<dyn Stream<Item = Result<T>> + Send>>;

const BETA_HEADER: &str = "OpenAI-Beta";
const BETA_VALUE: &str = "assistants=v2";

#[derive(Debug)]
pub(crate) struct Http {
    client: reqwest::Client,
    base_url: String,
    headers: HeaderMap,
    max_retries: u32,
    retry_delay: Duration,
}

impl Http {
    pub(crate) fn new(config: &ClientConfig) -> Result<Self> {
        let mut headers = HeaderMap::new();

        let mut authorization = HeaderValue::from_str(&format!("Bearer {}", config.api_key))
            .map_err(|_| Error::Config("the API key contains characters that cannot be sent in a header".into()))?;
        authorization.set_sensitive(true);
        headers.insert(AUTHORIZATION, authorization);

        if let Some(organization) = &config.organization {
            headers.insert("OpenAI-Organization", header_value("organization", organization)?);
        }

        if let Some(project) = &config.project {
            headers.insert("OpenAI-Project", header_value("project", project)?);
        }

        headers.insert(
            reqwest::header::USER_AGENT,
            HeaderValue::from_static(concat!("laravel-openai/", env!("CARGO_PKG_VERSION"))),
        );

        for (name, value) in &config.headers {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| Error::Config(format!("invalid header name [{name}]")))?;

            headers.insert(name, header_value("header", value)?);
        }

        // reqwest is built without a crypto provider and panics building a client without one.
        install_tls_provider();

        let client = reqwest::Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .build()?;

        Ok(Self {
            client,
            base_url: config.normalized_base_url()?,
            headers,
            max_retries: config.max_retries,
            retry_delay: config.retry_delay,
        })
    }

    fn builder(&self, request: &Request) -> Result<reqwest::RequestBuilder> {
        let method = match request.verb {
            Verb::Get => Method::GET,
            Verb::Post => Method::POST,
            Verb::Delete => Method::DELETE,
        };

        let mut builder = self
            .client
            .request(method, format!("{}{}", self.base_url, request.path))
            .headers(self.headers.clone());

        if request.beta {
            builder = builder.header(BETA_HEADER, BETA_VALUE);
        }

        if !request.query.is_empty() {
            builder = builder.query(&request.query);
        }

        Ok(match &request.body {
            Body::None => builder,
            Body::Json(value) => builder
                .header(CONTENT_TYPE, "application/json")
                .body(serde_json::to_vec(value)?),
            Body::Multipart(form) => builder.multipart(build_form(form)?),
        })
    }

    /// Send a request, retrying transient failures, and return the successful response.
    pub(crate) async fn send(&self, request: &Request) -> Result<Response> {
        let mut attempt = 0_u32;

        loop {
            let outcome = self.builder(request)?.send().await;

            let wait = match outcome {
                Ok(response) if response.status().is_success() => return Ok(response),
                Ok(response) => {
                    let status = response.status();
                    let retry_after = retry_after(&response);

                    if attempt >= self.max_retries || !retryable(status) {
                        let body = response.text().await.unwrap_or_default();

                        return Err(ApiError::from_body(status.as_u16(), &body).into());
                    }

                    retry_after.unwrap_or_else(|| self.backoff(attempt))
                }
                Err(error) => {
                    if attempt >= self.max_retries || !(error.is_connect() || error.is_timeout()) {
                        return Err(error.into());
                    }

                    self.backoff(attempt)
                }
            };

            attempt += 1;
            tokio::time::sleep(wait).await;
        }
    }

    fn backoff(&self, attempt: u32) -> Duration {
        self.retry_delay
            .saturating_mul(2_u32.saturating_pow(attempt))
            .min(Duration::from_secs(8))
    }
}

fn install_tls_provider() {
    static INSTALL: std::sync::Once = std::sync::Once::new();

    INSTALL.call_once(|| {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            #[expect(deprecated, reason = "the same provider laravel-rust installs")]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
    });
}

fn header_value(what: &str, value: &str) -> Result<HeaderValue> {
    HeaderValue::from_str(value).map_err(|_| Error::Config(format!("invalid {what} value")))
}

fn retryable(status: StatusCode) -> bool {
    matches!(status.as_u16(), 408 | 409 | 429) || status.is_server_error()
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds: f64 = response
        .headers()
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()?;

    (seconds.is_finite() && (0.0..=60.0).contains(&seconds)).then(|| Duration::from_secs_f64(seconds))
}

fn build_form(form: &Multipart) -> Result<Form> {
    let mut result = Form::new();

    for (name, value) in &form.fields {
        result = result.text(name.clone(), value.clone());
    }

    for (name, file) in &form.files {
        let part = Part::bytes(file.content.clone())
            .file_name(file.filename.clone())
            .mime_str(&file.mime())
            .map_err(|_| Error::Config(format!("invalid content type for [{}]", file.filename)))?;

        result = result.part(name.clone(), part);
    }

    Ok(result)
}

/// Decode a response body of server-sent events into typed items.
pub(crate) fn decode_stream<T>(response: Response) -> ApiStream<T>
where
    T: DeserializeOwned + Send + 'static,
{
    struct State {
        body: Pin<Box<dyn Stream<Item = reqwest::Result<Bytes>> + Send>>,
        parser: SseParser,
        queue: std::collections::VecDeque<crate::sse::SseEvent>,
        done: bool,
    }

    let state = State {
        body: Box::pin(response.bytes_stream()),
        parser: SseParser::new(),
        queue: std::collections::VecDeque::new(),
        done: false,
    };

    Box::pin(stream::unfold(state, |mut state| async move {
        loop {
            if let Some(event) = state.queue.pop_front() {
                if event.data.trim() == "[DONE]" {
                    return None;
                }

                return Some((decode_event(&event.data), state));
            }

            if state.done {
                return None;
            }

            match state.body.next().await {
                Some(Ok(chunk)) => state.queue.extend(state.parser.push(&chunk)),
                Some(Err(error)) => {
                    state.done = true;

                    return Some((Err(error.into()), state));
                }
                None => {
                    state.done = true;
                    state.queue.extend(state.parser.finish());
                }
            }
        }
    }))
}

/// Decode one event payload, turning an `{"error": {...}}` payload into an [`Error::Api`].
pub(crate) fn decode_event<T: DeserializeOwned>(data: &str) -> Result<T> {
    let value: Value = serde_json::from_str(data)?;

    if value.get("error").is_some_and(Value::is_object) {
        return Err(ApiError::from_body(500, data).into());
    }

    Ok(serde_json::from_value(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_payload_in_the_stream_becomes_an_api_error() {
        let result: Result<Value> = decode_event(r#"{"error":{"message":"overloaded","type":"server_error"}}"#);

        assert!(matches!(result, Err(Error::Api(error)) if error.message() == "overloaded"));
    }

    #[test]
    fn backoff_doubles_and_is_capped() {
        let http = Http::new(&ClientConfig::new("k"));

        assert!(http.is_ok_and(|http| {
            http.backoff(0) == Duration::from_millis(500)
                && http.backoff(1) == Duration::from_secs(1)
                && http.backoff(10) == Duration::from_secs(8)
        }));
    }
}
