# laravel-openai

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Laravel Rust counterpart of [`openai-php/laravel`](https://github.com/openai-php/laravel) (and the
[`openai-php/client`](https://github.com/openai-php/client) it wraps), by Nuno Maduro and Sandro Gehri. An OpenAI API
client for [Laravel Rust](https://laravel.com/rust) that also works without the framework.

A community package, not an official Laravel package.

## When to use this or the Laravel AI SDK

Laravel Rust 0.5 ships an official [AI SDK](https://laravel.com/rust/docs/ai) behind the `ai` feature. It gives one
API for several providers (Anthropic, OpenAI, Gemini, Laravel Cloud and others) with agents, tools, structured output
and streaming. If you want to prompt a model and may change provider later, use the AI SDK.

Use this package when you need the OpenAI API itself: Assistants, Threads, Runs, Vector stores, Files, Fine-tuning,
Batches, Moderations, or a request the OpenAI reference documents and a provider-neutral API does not expose. It also
works without the framework. The two can run in the same application.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x to 0.5.x) is in beta and its API may change before 1.0. All framework
> code lives in the `integration` module behind the `laravel` feature. The core client does not depend on it.

## Installation

```shell
cargo add laravel-openai
```

Without Laravel Rust:

```shell
cargo add laravel-openai --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_openai::OpenAIServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(OpenAIServiceProvider);
})
```

It registers the `openai` config section, an `OpenAI` singleton and the `openai:install` command. Run
`cargo run -- openai:install` to append blank `OPENAI_API_KEY` and `OPENAI_ORGANIZATION` lines to `.env` and
`.env.example`.

## Configuration

Same variable names as the PHP package's `config/openai.php`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `OPENAI_API_KEY` | none | API key. Resolving the client without it fails with `ApiKeyMissing`. |
| `OPENAI_ORGANIZATION` | none | Sent as `OpenAI-Organization`. |
| `OPENAI_PROJECT` | none | Sent as `OpenAI-Project`. |
| `OPENAI_BASE_URL` | `https://api.openai.com/v1` | Custom endpoint; a value without a scheme gets `https://`. |
| `OPENAI_REQUEST_TIMEOUT` | `30` | Request timeout in seconds. |
| `OPENAI_CONNECT_TIMEOUT` | `10` | Connect timeout in seconds (extra). |
| `OPENAI_MAX_RETRIES` | `0` | Retries on connection errors, 408, 409, 429 and 5xx (extra). |

## Usage

In Laravel Rust, `laravel_openai::openai()` plays the role of the `OpenAI` facade (`Inject<OpenAI>` works too):

```rust
let openai = laravel_openai::openai().await?;

let response = openai
    .responses()
    .create(serde_json::json!({ "model": "gpt-5", "input": "Hello!" }))
    .await?;

println!("{}", response.output_text());
```

Plain Rust:

```rust
use laravel_openai::{ChatMessage, ChatRequest, OpenAI};

let openai = OpenAI::builder().api_key("sk-...").organization("org-...").build()?;

let completion = openai
    .chat()
    .create(ChatRequest::new("gpt-4o").message(ChatMessage::user("Hello!")))
    .await?;

println!("{:?}", completion.content());
```

Parameters are anything that serializes to JSON, so `json!({...})` works like a PHP array. Typed builders
(`ChatRequest`, `ResponseRequest`, `EmbeddingRequest`, `ListParams`) are optional.

### Streaming

```rust
use futures_util::StreamExt;

let mut stream = openai.responses().create_stream(json!({ "model": "gpt-5", "input": "Tell a story" })).await?;

while let Some(event) = stream.next().await {
    if let Some(text) = event?.text_delta() {
        print!("{text}");
    }
}
```

### Files, images, audio

```rust
let file = openai.files().upload(FileUpload::new("data.jsonl", bytes), "fine-tune").await?;
let text = openai.audio().transcribe(FileUpload::new("clip.mp3", audio), json!({ "model": "whisper-1" })).await?;
let speech: Vec<u8> = openai.audio().speech(json!({ "model": "tts-1", "input": "Hi", "voice": "alloy" })).await?;
```

## Testing

`OpenAI::fake([...])` answers from a queue and records requests, like `OpenAI::fake()` in PHP. In a Laravel Rust test
swap it into the application:

```rust
use laravel_openai::{OpenAI, fake, resource};

let openai = OpenAI::fake([fake::response_text("awesome!")]);
app.swap(openai.clone());

// ... run the code under test ...

openai.assert_sent(resource::RESPONSES, |request| request.params["model"] == "gpt-5");
openai.assert_not_sent(resource::CHAT, |_| true);
```

Also `assert_sent_times`, `assert_nothing_sent`, `recorded()`, `fake::chat_text`, `fake::chat_stream`,
`fake::embeddings`, `FakeResponse::{bytes, stream, error}`.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `laravel` | yes | Config section, service provider, `openai()` helper, `openai:install`. |

## Coverage of the PHP package (estimated 80%)

| Feature | Status |
| --- | --- |
| Config: key, organization, project, base URI, timeout | done |
| Service provider, singleton client, missing-key error | done |
| Facade equivalent | done (`openai()`, `Inject<OpenAI>`) |
| `OpenAI::fake()` and `assertSent` family | done |
| `openai:install` | done (no config publish needed; no GitHub-star prompt) |
| Responses, Chat, Completions, Embeddings, Models, Moderations | done, with streaming |
| Images, Audio, Files, Fine-tuning, Batches | done |
| Assistants, Threads, Messages, Runs, Vector stores, Conversations | done |
| Typed response objects with `fake()` per type | partial (core types typed, rest `serde_json::Value`) |
| Containers, Skills, Vaults, Agents, Decisions | not done |
| Realtime | not done |
| Edits, FineTunes (legacy, removed upstream) | not applicable |
| Config file publish, deferred provider | not applicable (env based config, lazy singleton) |

Official API reference: <https://platform.openai.com/docs/api-reference> and the OpenAPI spec at
<https://github.com/openai/openai-openapi>.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-openai-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE). The package mirrors `openai-php/laravel` (MIT, Copyright (c) Nuno Maduro); its notice is in
[NOTICE](NOTICE).
