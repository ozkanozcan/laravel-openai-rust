//! Typed errors, mirroring the PHP package's `ApiKeyIsMissing` and the client's `ErrorException`.

use std::fmt;

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while talking to OpenAI.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No API key was configured (`ApiKeyIsMissing` in the PHP package).
    #[error("The OpenAI API Key is missing. Set OPENAI_API_KEY or call `api_key` on the builder.")]
    ApiKeyMissing,
    /// OpenAI answered with a non-2xx status or an `error` object.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The request never produced an OpenAI answer (connection, timeout, TLS, invalid body).
    ///
    /// The request URL is stripped from the error.
    #[error("OpenAI request failed: {0}")]
    Http(#[source] reqwest::Error),
    /// A request or response body could not be (de)serialized.
    #[error("OpenAI payload could not be processed: {0}")]
    Json(#[from] serde_json::Error),
    /// The client could not be built, for example because of an invalid base URL.
    #[error("Invalid OpenAI client configuration: {0}")]
    Config(String),
    /// The test fake ran out of queued responses or got one of the wrong shape.
    #[error("OpenAI fake: {0}")]
    Fake(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl Error {
    /// The HTTP status when this is an [`ApiError`].
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(error) => Some(error.status()),
            _ => None,
        }
    }
}

/// An error answered by the OpenAI API.
///
/// ```json
/// { "error": { "message": "...", "type": "invalid_request_error", "param": null, "code": "invalid_api_key" } }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    status: u16,
    message: String,
    kind: Option<String>,
    code: Option<String>,
    param: Option<String>,
}

impl ApiError {
    /// Create an error from a status and a message.
    #[must_use]
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            kind: None,
            code: None,
            param: None,
        }
    }

    /// Attach the `type` of the error object.
    #[must_use]
    pub fn with_type(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    /// Attach the `code` of the error object.
    #[must_use]
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Build an error from a response body, using the `error` object when there is one.
    #[must_use]
    pub fn from_body(status: u16, body: &str) -> Self {
        let parsed: Option<serde_json::Value> = serde_json::from_str(body).ok();
        let error = parsed.as_ref().and_then(|value| value.get("error"));

        let Some(error) = error.filter(|error| error.is_object()) else {
            let text = body.trim();
            let message = if text.is_empty() {
                format!("HTTP status {status}")
            } else {
                text.chars().take(500).collect()
            };

            return Self::new(status, message);
        };

        let text = |key: &str| match error.get(key) {
            Some(serde_json::Value::String(value)) => Some(value.clone()),
            Some(serde_json::Value::Number(value)) => Some(value.to_string()),
            _ => None,
        };

        Self {
            status,
            message: text("message").unwrap_or_else(|| format!("HTTP status {status}")),
            kind: text("type"),
            code: text("code"),
            param: text("param"),
        }
    }

    /// The HTTP status.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// The human readable message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The error `type`, such as `invalid_request_error`.
    #[must_use]
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// The error `code`, such as `invalid_api_key` or `rate_limit_exceeded`.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// The offending request parameter, when OpenAI names one.
    #[must_use]
    pub fn param(&self) -> Option<&str> {
        self.param.as_deref()
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OpenAI API error [{}]: {}", self.status, self.message)
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_error_object() {
        let body = r#"{"error":{"message":"Incorrect API key","type":"invalid_request_error","param":null,"code":"invalid_api_key"}}"#;
        let error = ApiError::from_body(401, body);

        assert_eq!(error.status(), 401);
        assert_eq!(error.message(), "Incorrect API key");
        assert_eq!(error.kind(), Some("invalid_request_error"));
        assert_eq!(error.code(), Some("invalid_api_key"));
        assert_eq!(error.param(), None);
    }

    #[test]
    fn falls_back_to_the_body_text() {
        assert_eq!(ApiError::from_body(502, "Bad gateway").message(), "Bad gateway");
        assert_eq!(ApiError::from_body(500, "").message(), "HTTP status 500");
    }
}
