//! An OpenAI API client for [Laravel Rust](https://laravel.com/rust), the counterpart of
//! [`openai-php/laravel`](https://github.com/openai-php/laravel).
//!
//! The crate has two layers:
//!
//! - The **core** ([`OpenAI`], [`ClientConfig`], [`Error`]) does not depend on any framework and
//!   compiles with `--no-default-features`. It covers the Responses, Chat Completions, Completions,
//!   Embeddings, Images, Audio, Files, Fine-tuning, Models, Moderations, Assistants, Threads,
//!   Batches, Vector Stores and Conversations endpoints, with streaming and a test [fake](OpenAI::fake).
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: the
//!   `openai` config section, the [`OpenAIServiceProvider`] that registers an [`OpenAI`] singleton, and
//!   the `openai:install` command.
//!
//! ```no_run
//! use laravel_openai::OpenAI;
//! use serde_json::json;
//!
//! # async fn demo() -> laravel_openai::Result<()> {
//! let openai = OpenAI::with_key("sk-...")?;
//!
//! let response = openai
//!     .responses()
//!     .create(json!({ "model": "gpt-5", "input": "Hello!" }))
//!     .await?;
//!
//! println!("{}", response.output_text());
//! # Ok(()) }
//! ```
//!
//! The API key is never logged, never part of an error and never shown by `Debug`.

mod builders;
mod client;
mod config;
mod error;
pub mod fake;
#[cfg(feature = "laravel")]
pub mod integration;
mod request;
mod resources;
pub mod sse;
mod transport;
mod types;

pub use builders::{ChatMessage, ChatRequest, EmbeddingRequest, ListParams, ResponseRequest};
pub use client::OpenAI;
pub use config::{ClientBuilder, ClientConfig, DEFAULT_BASE_URL};
pub use error::{ApiError, Error, Result};
pub use fake::{FakeResponse, RecordedRequest};
pub use request::FileUpload;
pub use resources::{
    Assistants, Audio, Batches, Chat, Completions, Conversations, Embeddings, Files, FineTuning, Images, Messages,
    Models, Moderations, Responses, Runs, Threads, VectorStoreFileBatches, VectorStoreFiles, VectorStores, resource,
};
pub use transport::ApiStream;
pub use types::{
    ChatChoice, ChatCompletion, ChatCompletionChunk, ChatMessageOut, ChunkChoice, Completion, CompletionChoice,
    Deleted, Embedding, EmbeddingsResponse, FileObject, Image, ImagesResponse, Json, Model, ModerationResponse,
    ModerationResult, Page, ResponseObject, ResponseStreamEvent, Transcription, Usage,
};

#[cfg(feature = "laravel")]
pub use integration::{OpenAIConfig, OpenAIServiceProvider, openai};
