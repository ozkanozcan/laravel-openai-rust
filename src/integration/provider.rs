use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::client::OpenAI;
use crate::integration::config::OpenAIConfig;

/// Registers the `openai` config section, the [`OpenAI`] singleton and `openai:install`.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_openai::OpenAIServiceProvider);
/// })
/// ```
///
/// Resolve the client anywhere with `laravel_openai::openai().await?`, `laravel::resolve::<OpenAI>().await?`
/// or `Inject<OpenAI>`. Resolving without `OPENAI_API_KEY` fails with
/// [`Error::ApiKeyMissing`](crate::Error::ApiKeyMissing), as the PHP provider throws `ApiKeyIsMissing`.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenAIServiceProvider;

impl ServiceProvider for OpenAIServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<OpenAIConfig>();

            Ok(OpenAI::new(settings.client_config())?)
        });

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
