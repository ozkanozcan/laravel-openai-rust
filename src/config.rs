//! Framework-independent client settings.

use std::fmt;
use std::time::Duration;

use crate::error::{Error, Result};

/// The default API base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Settings for [`OpenAI`](crate::OpenAI), the equivalent of `config/openai.php`.
#[derive(Clone)]
pub struct ClientConfig {
    /// API key (`OPENAI_API_KEY`). Required.
    pub api_key: String,
    /// Organization id (`OPENAI_ORGANIZATION`), sent as `OpenAI-Organization`.
    pub organization: Option<String>,
    /// Project id (`OPENAI_PROJECT`), sent as `OpenAI-Project`.
    pub project: Option<String>,
    /// API base URL (`OPENAI_BASE_URL`). A value without a scheme gets `https://`.
    pub base_url: String,
    /// Maximum time for a whole request (`OPENAI_REQUEST_TIMEOUT`, seconds).
    pub timeout: Duration,
    /// Maximum time to establish a connection.
    pub connect_timeout: Duration,
    /// How many times to retry on connection errors, 408, 409, 429 and 5xx. Zero disables retries.
    pub max_retries: u32,
    /// Delay before the first retry; it doubles on each retry unless the server sends `Retry-After`.
    pub retry_delay: Duration,
    /// Extra headers sent with every request.
    pub headers: Vec<(String, String)>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            organization: None,
            project: None,
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
            max_retries: 0,
            retry_delay: Duration::from_millis(500),
            headers: Vec::new(),
        }
    }
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientConfig")
            .field(
                "api_key",
                &if self.api_key.is_empty() {
                    "<unset>"
                } else {
                    "<redacted>"
                },
            )
            .field("organization", &self.organization)
            .field("project", &self.project)
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

impl ClientConfig {
    /// Settings with an API key and the defaults for everything else.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            ..Self::default()
        }
    }

    /// The base URL with a scheme and without a trailing slash.
    pub(crate) fn normalized_base_url(&self) -> Result<String> {
        let trimmed = self.base_url.trim().trim_end_matches('/');

        if trimmed.is_empty() {
            return Ok(DEFAULT_BASE_URL.to_owned());
        }

        let url = if trimmed.contains("://") {
            trimmed.to_owned()
        } else {
            format!("https://{trimmed}")
        };

        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err(Error::Config(format!("unsupported base URL scheme in [{url}]")));
        }

        Ok(url)
    }
}

/// Builds an [`OpenAI`](crate::OpenAI) client, like the PHP `OpenAI::factory()`.
#[derive(Debug, Clone, Default)]
pub struct ClientBuilder {
    config: ClientConfig,
}

impl ClientBuilder {
    /// A builder with the default settings.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the API key.
    #[must_use]
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.config.api_key = api_key.into();
        self
    }

    /// Set the organization id.
    #[must_use]
    pub fn organization(mut self, organization: impl Into<String>) -> Self {
        self.config.organization = Some(organization.into()).filter(|value| !value.is_empty());
        self
    }

    /// Set the project id.
    #[must_use]
    pub fn project(mut self, project: impl Into<String>) -> Self {
        self.config.project = Some(project.into()).filter(|value| !value.is_empty());
        self
    }

    /// Set the API base URL, for proxies and compatible servers.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.config.base_url = base_url.into();
        self
    }

    /// Set the request timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    /// Set the connect timeout.
    #[must_use]
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.config.connect_timeout = timeout;
        self
    }

    /// Retry up to `times` times on transient failures.
    #[must_use]
    pub fn max_retries(mut self, times: u32) -> Self {
        self.config.max_retries = times;
        self
    }

    /// Set the delay before the first retry.
    #[must_use]
    pub fn retry_delay(mut self, delay: Duration) -> Self {
        self.config.retry_delay = delay;
        self
    }

    /// Send an extra header with every request.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.config.headers.push((name.into(), value.into()));
        self
    }

    /// Build the client.
    ///
    /// # Errors
    ///
    /// [`Error::ApiKeyMissing`] without an API key, or [`Error::Config`] for an invalid setting.
    pub fn build(self) -> Result<crate::OpenAI> {
        crate::OpenAI::new(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_url_gets_a_scheme_and_loses_the_trailing_slash() {
        let mut config = ClientConfig::new("k");

        config.base_url = "api.openai.com/v1/".into();
        assert_eq!(
            config.normalized_base_url().ok().as_deref(),
            Some("https://api.openai.com/v1")
        );

        config.base_url = "http://localhost:8080/v1".into();
        assert_eq!(
            config.normalized_base_url().ok().as_deref(),
            Some("http://localhost:8080/v1")
        );

        config.base_url = String::new();
        assert_eq!(config.normalized_base_url().ok().as_deref(), Some(DEFAULT_BASE_URL));

        config.base_url = "ftp://example.com".into();
        assert!(config.normalized_base_url().is_err());
    }

    #[test]
    fn debug_hides_the_key() {
        let config = ClientConfig::new("sk-secret-123");

        assert!(!format!("{config:?}").contains("sk-secret-123"));
    }
}
