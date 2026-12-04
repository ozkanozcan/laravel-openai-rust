//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::OpenAI`]) never depends on it.

mod command;
mod config;
mod provider;

use std::sync::Arc;

pub use config::OpenAIConfig;
pub use provider::OpenAIServiceProvider;

use crate::OpenAI;

/// The application's [`OpenAI`] client, the equivalent of the `OpenAI` facade.
///
/// Call it inside a request, command or job (an application scope). In tests swap the client with
/// `app.swap(OpenAI::fake([...]))` and every resolution returns the fake.
///
/// # Errors
///
/// An error when the container cannot build the client, for example because `OPENAI_API_KEY` is not set.
pub async fn openai() -> ::laravel::Result<Arc<OpenAI>> {
    Ok(::laravel::resolve::<OpenAI>().await?.into())
}
