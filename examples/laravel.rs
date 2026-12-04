//! The Laravel Rust integration: the provider registers an `OpenAI` singleton from `config/openai`.
//!
//! ```shell
//! OPENAI_API_KEY=sk-... cargo run --example laravel
//! ```

use laravel::Application;
use laravel_openai::{OpenAIServiceProvider, ResponseRequest};

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(OpenAIServiceProvider);
        })
        .create();

    let text = app
        .scope(async || {
            let openai = laravel_openai::openai().await?;
            let response = openai
                .responses()
                .create(ResponseRequest::new("gpt-5-mini", "Hello!"))
                .await?;

            Ok::<_, laravel::Error>(response.output_text())
        })
        .await?;

    println!("{text}");

    Ok(())
}
