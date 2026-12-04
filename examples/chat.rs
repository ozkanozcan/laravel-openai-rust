//! Plain Rust, no framework: a streamed chat completion.
//!
//! ```shell
//! OPENAI_API_KEY=sk-... cargo run --example chat --no-default-features
//! ```

use futures_util::StreamExt;
use laravel_openai::{ChatMessage, ChatRequest, OpenAI};

#[tokio::main]
async fn main() -> laravel_openai::Result<()> {
    let api_key = std::env::var("OPENAI_API_KEY").unwrap_or_default();
    let openai = OpenAI::builder().api_key(api_key).build()?;

    let request = ChatRequest::new("gpt-4o-mini").message(ChatMessage::user("Say hello in five words."));

    let mut stream = openai.chat().create_stream(&request).await?;

    while let Some(chunk) = stream.next().await {
        if let Some(text) = chunk?.delta_content() {
            print!("{text}");
        }
    }

    println!();

    Ok(())
}
