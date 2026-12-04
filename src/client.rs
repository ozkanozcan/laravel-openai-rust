//! The [`OpenAI`] client.

use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::{ClientBuilder, ClientConfig};
use crate::error::{Error, Result};
use crate::fake::{FakeResponse, FakeState, RecordedRequest};
use crate::request::{Body, Request};
use crate::transport::{ApiStream, Http, decode_event, decode_stream};

#[derive(Debug)]
enum Backend {
    Http(Http),
    Fake(Arc<FakeState>),
}

#[derive(Debug)]
struct Inner {
    config: ClientConfig,
    backend: Backend,
}

/// The OpenAI API client. Cloning is cheap and shares the connection pool.
///
/// Resources are reached through methods that mirror the PHP client: [`responses`](Self::responses),
/// [`chat`](Self::chat), [`embeddings`](Self::embeddings), [`images`](Self::images), [`audio`](Self::audio),
/// [`files`](Self::files), [`fine_tuning`](Self::fine_tuning), [`models`](Self::models),
/// [`moderations`](Self::moderations), [`assistants`](Self::assistants), [`threads`](Self::threads),
/// [`batches`](Self::batches), [`vector_stores`](Self::vector_stores) and [`conversations`](Self::conversations).
///
/// Request parameters are anything that serializes to a JSON object, so `serde_json::json!` works as
/// `[...]` arrays do in PHP.
#[derive(Debug, Clone)]
pub struct OpenAI {
    inner: Arc<Inner>,
}

impl OpenAI {
    /// Start building a client, like the PHP `OpenAI::factory()`.
    #[must_use]
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// A client with an API key and the default settings, like the PHP `OpenAI::client($apiKey)`.
    ///
    /// # Errors
    ///
    /// [`Error::ApiKeyMissing`] when the key is empty.
    pub fn with_key(api_key: impl Into<String>) -> Result<Self> {
        Self::new(ClientConfig::new(api_key))
    }

    /// A client for these settings.
    ///
    /// # Errors
    ///
    /// [`Error::ApiKeyMissing`] when the key is empty, or [`Error::Config`] for an invalid setting.
    pub fn new(config: ClientConfig) -> Result<Self> {
        if config.api_key.trim().is_empty() {
            return Err(Error::ApiKeyMissing);
        }

        let backend = Backend::Http(Http::new(&config)?);

        Ok(Self {
            inner: Arc::new(Inner { config, backend }),
        })
    }

    /// A client that never touches the network and answers from `responses`, in order, like the PHP
    /// `OpenAI::fake([...])`. Every request is recorded for the `assert_*` methods.
    #[must_use]
    pub fn fake(responses: impl IntoIterator<Item = impl Into<FakeResponse>>) -> Self {
        let state = FakeState::new(responses.into_iter().map(Into::into));

        Self {
            inner: Arc::new(Inner {
                config: ClientConfig::new("fake"),
                backend: Backend::Fake(Arc::new(state)),
            }),
        }
    }

    /// The settings this client was built with.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.inner.config
    }

    /// Whether this client is a [fake](Self::fake).
    #[must_use]
    pub fn is_fake(&self) -> bool {
        matches!(self.inner.backend, Backend::Fake(_))
    }

    fn fake_state(&self) -> Option<&Arc<FakeState>> {
        match &self.inner.backend {
            Backend::Fake(state) => Some(state),
            Backend::Http(_) => None,
        }
    }

    // ----- fake assertions -------------------------------------------------------------------

    /// Queue one more fake answer.
    pub fn push_response(&self, response: impl Into<FakeResponse>) {
        if let Some(state) = self.fake_state() {
            state.push(response.into());
        }
    }

    /// Every request the fake received so far.
    #[must_use]
    pub fn recorded(&self) -> Vec<RecordedRequest> {
        self.fake_state().map(|state| state.recorded()).unwrap_or_default()
    }

    /// How many queued answers were not used yet.
    #[must_use]
    pub fn remaining_responses(&self) -> usize {
        self.fake_state().map(|state| state.remaining()).unwrap_or_default()
    }

    /// Assert a request to `resource` matching `callback` was sent, like PHP `assertSent`.
    ///
    /// # Panics
    ///
    /// When no request matches, or when this client is not a fake.
    #[track_caller]
    pub fn assert_sent(&self, resource: &str, callback: impl Fn(&RecordedRequest) -> bool) {
        self.assert_sent_times(resource, 1.., callback);
    }

    /// Assert the number of matching requests is in `times`, like PHP `assertSent($resource, $count)`.
    ///
    /// # Panics
    ///
    /// When the count is outside `times`, or when this client is not a fake.
    #[track_caller]
    pub fn assert_sent_times(
        &self,
        resource: &str,
        times: impl std::ops::RangeBounds<usize> + std::fmt::Debug,
        callback: impl Fn(&RecordedRequest) -> bool,
    ) {
        assert!(self.is_fake(), "assertions need a client created with OpenAI::fake");

        let count = self
            .recorded()
            .iter()
            .filter(|request| request.resource == resource && callback(request))
            .count();

        assert!(
            times.contains(&count),
            "expected {times:?} matching [{resource}] requests, found {count}"
        );
    }

    /// Assert no matching request to `resource` was sent, like PHP `assertNotSent`.
    ///
    /// # Panics
    ///
    /// When a request matches, or when this client is not a fake.
    #[track_caller]
    pub fn assert_not_sent(&self, resource: &str, callback: impl Fn(&RecordedRequest) -> bool) {
        self.assert_sent_times(resource, 0..=0, callback);
    }

    /// Assert nothing at all was sent, like PHP `assertNothingSent`.
    ///
    /// # Panics
    ///
    /// When any request was sent, or when this client is not a fake.
    #[track_caller]
    pub fn assert_nothing_sent(&self) {
        assert!(self.is_fake(), "assertions need a client created with OpenAI::fake");

        let recorded = self.recorded();

        assert!(
            recorded.is_empty(),
            "unexpected OpenAI requests were sent: {recorded:?}"
        );
    }

    // ----- transport -------------------------------------------------------------------------

    fn record(state: &FakeState, request: &Request) {
        state.record(RecordedRequest {
            resource: request.resource,
            method: request.method,
            http_method: request.verb.as_str(),
            path: request.path.clone(),
            params: request.params(),
        });
    }

    fn next_fake(state: &FakeState, request: &Request) -> Result<FakeResponse> {
        Self::record(state, request);

        match state.next() {
            Some(FakeResponse::Error(error)) => Err(error.into()),
            Some(response) => Ok(response),
            None => Err(Error::Fake(format!(
                "no fake response left for [{}::{}]",
                request.resource, request.method
            ))),
        }
    }

    /// Send a request and decode the JSON answer.
    pub(crate) async fn run<T: DeserializeOwned>(&self, request: Request) -> Result<T> {
        let value = match &self.inner.backend {
            Backend::Http(http) => {
                let response = http.send(&request).await?;
                let bytes = response.bytes().await?;

                if bytes.iter().all(u8::is_ascii_whitespace) {
                    Value::Null
                } else {
                    serde_json::from_slice(&bytes)?
                }
            }
            Backend::Fake(state) => match Self::next_fake(state, &request)? {
                FakeResponse::Json(value) => value,
                FakeResponse::Bytes(bytes) => serde_json::from_slice(&bytes)?,
                _ => return Err(Error::Fake(wrong_shape(&request, "a JSON response"))),
            },
        };

        Ok(serde_json::from_value(value)?)
    }

    /// Send a request and return the raw body.
    pub(crate) async fn run_bytes(&self, request: Request) -> Result<Vec<u8>> {
        match &self.inner.backend {
            Backend::Http(http) => Ok(http.send(&request).await?.bytes().await?.to_vec()),
            Backend::Fake(state) => match Self::next_fake(state, &request)? {
                FakeResponse::Bytes(bytes) => Ok(bytes),
                FakeResponse::Json(value) => Ok(match value {
                    Value::String(text) => text.into_bytes(),
                    other => serde_json::to_vec(&other)?,
                }),
                _ => Err(Error::Fake(wrong_shape(&request, "a raw or JSON response"))),
            },
        }
    }

    /// Send a request and decode the server-sent events of the answer.
    pub(crate) async fn run_stream<T>(&self, request: Request) -> Result<ApiStream<T>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        match &self.inner.backend {
            Backend::Http(http) => Ok(decode_stream(http.send(&request).await?)),
            Backend::Fake(state) => match Self::next_fake(state, &request)? {
                FakeResponse::Stream(events) => {
                    let items: Vec<Result<T>> = events
                        .into_iter()
                        .map(|event| decode_event(&event.to_string()))
                        .collect();

                    Ok(Box::pin(futures_util::stream::iter(items)))
                }
                _ => Err(Error::Fake(wrong_shape(&request, "a stream response"))),
            },
        }
    }
}

fn wrong_shape(request: &Request, wanted: &str) -> String {
    let body = match &request.body {
        Body::Json(_) => "json",
        Body::Multipart(_) => "multipart",
        Body::None => "empty",
    };

    format!(
        "[{}::{}] ({body} request) needs {wanted}, but the next queued answer has another shape",
        request.resource, request.method
    )
}
