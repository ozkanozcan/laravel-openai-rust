//! One module per group of endpoints. Each resource is a cheap handle borrowed from [`OpenAI`](crate::OpenAI).

mod assistants;
mod core;
mod media;
mod stores;
mod tuning;

pub use assistants::{Assistants, Messages, Runs, Threads};
pub use core::{Chat, Completions, Embeddings, Models, Moderations, Responses};
pub use media::{Audio, Files, Images};
pub use stores::{Conversations, VectorStoreFileBatches, VectorStoreFiles, VectorStores};
pub use tuning::{Batches, FineTuning};

use serde::Serialize;
use serde_json::Value;

use crate::error::Result;
use crate::request::{FileUpload, Multipart};

/// Names of the resources, as recorded by the fake and used with
/// [`OpenAI::assert_sent`](crate::OpenAI::assert_sent).
pub mod resource {
    /// `responses()`.
    pub const RESPONSES: &str = "responses";
    /// `chat()`.
    pub const CHAT: &str = "chat";
    /// `completions()`.
    pub const COMPLETIONS: &str = "completions";
    /// `embeddings()`.
    pub const EMBEDDINGS: &str = "embeddings";
    /// `models()`.
    pub const MODELS: &str = "models";
    /// `moderations()`.
    pub const MODERATIONS: &str = "moderations";
    /// `images()`.
    pub const IMAGES: &str = "images";
    /// `audio()`.
    pub const AUDIO: &str = "audio";
    /// `files()`.
    pub const FILES: &str = "files";
    /// `fine_tuning()`.
    pub const FINE_TUNING: &str = "fine_tuning";
    /// `batches()`.
    pub const BATCHES: &str = "batches";
    /// `assistants()`.
    pub const ASSISTANTS: &str = "assistants";
    /// `threads()`.
    pub const THREADS: &str = "threads";
    /// `threads().messages()`.
    pub const MESSAGES: &str = "messages";
    /// `threads().runs()`.
    pub const RUNS: &str = "runs";
    /// `vector_stores()`.
    pub const VECTOR_STORES: &str = "vector_stores";
    /// `vector_stores().files()`.
    pub const VECTOR_STORE_FILES: &str = "vector_store_files";
    /// `vector_stores().file_batches()`.
    pub const VECTOR_STORE_FILE_BATCHES: &str = "vector_store_file_batches";
    /// `conversations()`.
    pub const CONVERSATIONS: &str = "conversations";
}

/// Turn parameters into a multipart form: strings are sent as text, arrays as repeated `name[]`
/// fields, objects as JSON text, and `files` as file parts.
pub(crate) fn form(params: impl Serialize, files: Vec<(&str, FileUpload)>) -> Result<Multipart> {
    let mut form = Multipart::default();

    if let Value::Object(map) = serde_json::to_value(params)? {
        for (key, value) in map {
            match value {
                Value::Null => {}
                Value::String(text) => form.fields.push((key, text)),
                Value::Array(items) => {
                    for item in items {
                        let text = match item {
                            Value::String(text) => text,
                            other => other.to_string(),
                        };

                        form.fields.push((format!("{key}[]"), text));
                    }
                }
                other => form.fields.push((key, other.to_string())),
            }
        }
    }

    form.files = files.into_iter().map(|(name, file)| (name.to_owned(), file)).collect();

    Ok(form)
}

macro_rules! handle {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, Copy)]
            pub struct $name<'a> {
                pub(crate) client: &'a crate::OpenAI,
            }

            impl<'a> $name<'a> {
                pub(crate) fn new(client: &'a crate::OpenAI) -> Self {
                    Self { client }
                }
            }
        )*
    };
}

pub(crate) use handle;

impl crate::OpenAI {
    /// The Responses API: `/responses`.
    #[must_use]
    pub fn responses(&self) -> Responses<'_> {
        Responses::new(self)
    }

    /// Chat completions: `/chat/completions`.
    #[must_use]
    pub fn chat(&self) -> Chat<'_> {
        Chat::new(self)
    }

    /// Legacy text completions: `/completions`.
    #[must_use]
    pub fn completions(&self) -> Completions<'_> {
        Completions::new(self)
    }

    /// Embeddings: `/embeddings`.
    #[must_use]
    pub fn embeddings(&self) -> Embeddings<'_> {
        Embeddings::new(self)
    }

    /// Models: `/models`.
    #[must_use]
    pub fn models(&self) -> Models<'_> {
        Models::new(self)
    }

    /// Moderations: `/moderations`.
    #[must_use]
    pub fn moderations(&self) -> Moderations<'_> {
        Moderations::new(self)
    }

    /// Images: `/images/generations`, `/images/edits`, `/images/variations`.
    #[must_use]
    pub fn images(&self) -> Images<'_> {
        Images::new(self)
    }

    /// Audio: speech, transcriptions, translations.
    #[must_use]
    pub fn audio(&self) -> Audio<'_> {
        Audio::new(self)
    }

    /// Files: `/files`.
    #[must_use]
    pub fn files(&self) -> Files<'_> {
        Files::new(self)
    }

    /// Fine-tuning jobs: `/fine_tuning/jobs`.
    #[must_use]
    pub fn fine_tuning(&self) -> FineTuning<'_> {
        FineTuning::new(self)
    }

    /// Batches: `/batches`.
    #[must_use]
    pub fn batches(&self) -> Batches<'_> {
        Batches::new(self)
    }

    /// Assistants (beta): `/assistants`.
    #[must_use]
    pub fn assistants(&self) -> Assistants<'_> {
        Assistants::new(self)
    }

    /// Threads, messages and runs (beta): `/threads`.
    #[must_use]
    pub fn threads(&self) -> Threads<'_> {
        Threads::new(self)
    }

    /// Vector stores: `/vector_stores`.
    #[must_use]
    pub fn vector_stores(&self) -> VectorStores<'_> {
        VectorStores::new(self)
    }

    /// Conversations: `/conversations`.
    #[must_use]
    pub fn conversations(&self) -> Conversations<'_> {
        Conversations::new(self)
    }
}
