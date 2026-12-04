use std::fmt;
use std::time::Duration;

use ::laravel::config::Section;
use ::laravel::time::ExactDuration;

use crate::config::{ClientConfig, DEFAULT_BASE_URL};

/// The `openai` configuration section, read from the environment (`config/openai.php` in PHP).
///
/// Override single fields in `src/app.rs` with
/// `config.section_mut::<OpenAIConfig>().max_retries = 2`.
#[derive(Clone, Section)]
pub struct OpenAIConfig {
    /// API key.
    #[env("OPENAI_API_KEY")]
    pub api_key: Option<String>,
    /// Organization id.
    #[env("OPENAI_ORGANIZATION")]
    pub organization: Option<String>,
    /// Project id.
    #[env("OPENAI_PROJECT")]
    pub project: Option<String>,
    /// API base URL, for proxies and compatible servers.
    #[env("OPENAI_BASE_URL")]
    pub base_url: Option<String>,
    /// Request timeout.
    #[env("OPENAI_REQUEST_TIMEOUT", seconds, default = 30)]
    pub request_timeout: ExactDuration,
    /// Connect timeout.
    #[env("OPENAI_CONNECT_TIMEOUT", seconds, default = 10)]
    pub connect_timeout: ExactDuration,
    /// How many times to retry transient failures.
    #[env("OPENAI_MAX_RETRIES", default = 0)]
    pub max_retries: u32,
}

impl fmt::Debug for OpenAIConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAIConfig")
            .field(
                "api_key",
                &if self.api_key.as_deref().is_none_or(str::is_empty) {
                    "<unset>"
                } else {
                    "<redacted>"
                },
            )
            .field("organization", &self.organization)
            .field("project", &self.project)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl OpenAIConfig {
    /// The framework-independent client settings for this section.
    #[must_use]
    pub fn client_config(&self) -> ClientConfig {
        let non_empty = |value: &Option<String>| value.clone().filter(|value| !value.trim().is_empty());

        ClientConfig {
            api_key: self.api_key.clone().unwrap_or_default(),
            organization: non_empty(&self.organization),
            project: non_empty(&self.project),
            base_url: non_empty(&self.base_url).unwrap_or_else(|| DEFAULT_BASE_URL.to_owned()),
            timeout: Duration::from(self.request_timeout),
            connect_timeout: Duration::from(self.connect_timeout),
            max_retries: self.max_retries,
            ..ClientConfig::default()
        }
    }
}
