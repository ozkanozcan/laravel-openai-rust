//! Typed answers for the endpoints most applications read. Every type keeps the fields it does not
//! model in `extra`, so a new API field never breaks decoding. The other endpoints return
//! [`serde_json::Value`] or [`Page`].

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Any JSON object returned by an endpoint without a dedicated type.
pub type Json = Value;

/// Token usage. Chat and completions use `prompt_*`/`completion_*`, Responses uses `input_*`/`output_*`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Usage {
    /// Prompt tokens (chat, completions, embeddings).
    #[serde(default)]
    pub prompt_tokens: Option<u64>,
    /// Completion tokens (chat, completions).
    #[serde(default)]
    pub completion_tokens: Option<u64>,
    /// Input tokens (Responses).
    #[serde(default)]
    pub input_tokens: Option<u64>,
    /// Output tokens (Responses).
    #[serde(default)]
    pub output_tokens: Option<u64>,
    /// Total tokens.
    #[serde(default)]
    pub total_tokens: Option<u64>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A response from `POST /responses`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ResponseObject {
    /// The response id, `resp_...`.
    #[serde(default)]
    pub id: String,
    /// Always `response`.
    #[serde(default)]
    pub object: String,
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub created_at: Option<f64>,
    /// `completed`, `in_progress`, `failed`, `incomplete`, `cancelled` or `queued`.
    #[serde(default)]
    pub status: Option<String>,
    /// The model that produced the response.
    #[serde(default)]
    pub model: String,
    /// The output items: messages, tool calls, reasoning.
    #[serde(default)]
    pub output: Vec<Value>,
    /// Token usage.
    #[serde(default)]
    pub usage: Option<Usage>,
    /// Set when the response failed.
    #[serde(default)]
    pub error: Option<Value>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ResponseObject {
    /// The concatenated text of every `output_text` part, like `$response->outputText` in PHP.
    #[must_use]
    pub fn output_text(&self) -> String {
        self.output
            .iter()
            .filter(|item| item.get("type").and_then(Value::as_str) == Some("message"))
            .filter_map(|item| item.get("content").and_then(Value::as_array))
            .flatten()
            .filter(|part| part.get("type").and_then(Value::as_str) == Some("output_text"))
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect()
    }
}

/// A chat completion from `POST /chat/completions`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ChatCompletion {
    /// The completion id, `chatcmpl-...`.
    #[serde(default)]
    pub id: String,
    /// Always `chat.completion`.
    #[serde(default)]
    pub object: String,
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub created: Option<u64>,
    /// The model that produced the completion.
    #[serde(default)]
    pub model: String,
    /// The choices.
    #[serde(default)]
    pub choices: Vec<ChatChoice>,
    /// Token usage.
    #[serde(default)]
    pub usage: Option<Usage>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ChatCompletion {
    /// The text of the first choice.
    #[must_use]
    pub fn content(&self) -> Option<&str> {
        self.choices.first()?.message.content.as_deref()
    }
}

/// One choice of a [`ChatCompletion`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ChatChoice {
    /// The choice index.
    #[serde(default)]
    pub index: u32,
    /// The assistant message.
    #[serde(default)]
    pub message: ChatMessageOut,
    /// `stop`, `length`, `tool_calls`, `content_filter`.
    #[serde(default)]
    pub finish_reason: Option<String>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The assistant message of a choice.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ChatMessageOut {
    /// Always `assistant`.
    #[serde(default)]
    pub role: String,
    /// The text, empty when the model only called tools.
    #[serde(default)]
    pub content: Option<String>,
    /// A refusal message.
    #[serde(default)]
    pub refusal: Option<String>,
    /// Tool calls the model wants executed.
    #[serde(default)]
    pub tool_calls: Vec<Value>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One streamed chunk of a chat completion.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ChatCompletionChunk {
    /// The completion id.
    #[serde(default)]
    pub id: String,
    /// Always `chat.completion.chunk`.
    #[serde(default)]
    pub object: String,
    /// The model.
    #[serde(default)]
    pub model: String,
    /// The chunk choices.
    #[serde(default)]
    pub choices: Vec<ChunkChoice>,
    /// Usage, only on the last chunk and only when requested.
    #[serde(default)]
    pub usage: Option<Usage>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ChatCompletionChunk {
    /// The text delta of the first choice.
    #[must_use]
    pub fn delta_content(&self) -> Option<&str> {
        self.choices.first()?.delta.content.as_deref()
    }
}

/// One choice of a [`ChatCompletionChunk`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ChunkChoice {
    /// The choice index.
    #[serde(default)]
    pub index: u32,
    /// The change since the last chunk.
    #[serde(default)]
    pub delta: ChatMessageOut,
    /// Set on the last chunk of a choice.
    #[serde(default)]
    pub finish_reason: Option<String>,
}

/// A legacy completion from `POST /completions`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Completion {
    /// The completion id.
    #[serde(default)]
    pub id: String,
    /// The model.
    #[serde(default)]
    pub model: String,
    /// The choices.
    #[serde(default)]
    pub choices: Vec<CompletionChoice>,
    /// Token usage.
    #[serde(default)]
    pub usage: Option<Usage>,
    /// Fields not modelled here.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One choice of a [`Completion`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct CompletionChoice {
    /// The generated text.
    #[serde(default)]
    pub text: String,
    /// The choice index.
    #[serde(default)]
    pub index: u32,
    /// Why generation stopped.
    #[serde(default)]
    pub finish_reason: Option<String>,
}

/// The answer of `POST /embeddings`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct EmbeddingsResponse {
    /// The model.
    #[serde(default)]
    pub model: String,
    /// One embedding per input.
    #[serde(default)]
    pub data: Vec<Embedding>,
    /// Token usage.
    #[serde(default)]
    pub usage: Option<Usage>,
}

/// One embedding vector.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Embedding {
    /// The index of the input.
    #[serde(default)]
    pub index: u32,
    /// The vector. Empty when `encoding_format` is `base64`.
    #[serde(default, deserialize_with = "vector_or_empty")]
    pub embedding: Vec<f32>,
}

fn vector_or_empty<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<f32>, D::Error> {
    match Value::deserialize(deserializer)? {
        Value::Array(items) => Ok(items
            .iter()
            .filter_map(Value::as_f64)
            .map(|number| {
                #[expect(clippy::cast_possible_truncation, reason = "embeddings are f32 by convention")]
                let narrowed = number as f32;

                narrowed
            })
            .collect()),
        _ => Ok(Vec::new()),
    }
}

/// A model from `GET /models`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Model {
    /// The model id, such as `gpt-5`.
    #[serde(default)]
    pub id: String,
    /// Always `model`.
    #[serde(default)]
    pub object: String,
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub created: Option<u64>,
    /// The owner.
    #[serde(default)]
    pub owned_by: String,
}

/// A list of objects with cursor pagination.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Page<T = Value> {
    /// The items.
    #[serde(default = "Vec::new")]
    pub data: Vec<T>,
    /// Whether more items follow.
    #[serde(default)]
    pub has_more: bool,
    /// The id of the first item, for `before`.
    #[serde(default)]
    pub first_id: Option<String>,
    /// The id of the last item, for `after`.
    #[serde(default)]
    pub last_id: Option<String>,
}

impl<T> Default for Page<T> {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            has_more: false,
            first_id: None,
            last_id: None,
        }
    }
}

/// The answer of a delete call.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Deleted {
    /// The id of the deleted object.
    #[serde(default)]
    pub id: String,
    /// The object type.
    #[serde(default)]
    pub object: String,
    /// Whether it was deleted.
    #[serde(default)]
    pub deleted: bool,
}

/// An uploaded file.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct FileObject {
    /// The file id, `file-...`.
    #[serde(default)]
    pub id: String,
    /// The size in bytes.
    #[serde(default)]
    pub bytes: u64,
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub created_at: u64,
    /// The file name.
    #[serde(default)]
    pub filename: String,
    /// The purpose, such as `assistants`, `fine-tune`, `batch`.
    #[serde(default)]
    pub purpose: String,
    /// Processing status, when reported.
    #[serde(default)]
    pub status: Option<String>,
}

/// The answer of the image endpoints.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ImagesResponse {
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub created: u64,
    /// The images.
    #[serde(default)]
    pub data: Vec<Image>,
    /// Token usage, for the GPT image models.
    #[serde(default)]
    pub usage: Option<Value>,
}

/// One generated image.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Image {
    /// A URL, for models that return URLs.
    #[serde(default)]
    pub url: Option<String>,
    /// The image as base64.
    #[serde(default)]
    pub b64_json: Option<String>,
    /// The prompt the model actually used.
    #[serde(default)]
    pub revised_prompt: Option<String>,
}

/// The answer of the transcription and translation endpoints (JSON formats).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Transcription {
    /// The text.
    #[serde(default)]
    pub text: String,
    /// Fields of `verbose_json` and others.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The answer of `POST /moderations`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ModerationResponse {
    /// The id.
    #[serde(default)]
    pub id: String,
    /// The moderation model.
    #[serde(default)]
    pub model: String,
    /// One result per input.
    #[serde(default)]
    pub results: Vec<ModerationResult>,
}

/// The verdict for one input.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ModerationResult {
    /// Whether any category was flagged.
    #[serde(default)]
    pub flagged: bool,
    /// Per category flags.
    #[serde(default)]
    pub categories: Map<String, Value>,
    /// Per category scores.
    #[serde(default)]
    pub category_scores: Map<String, Value>,
}

/// A streamed event of the Responses API.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct ResponseStreamEvent {
    /// The event type, such as `response.output_text.delta` or `response.completed`.
    #[serde(default, rename = "type")]
    pub kind: String,
    /// The text of an `output_text.delta` event.
    #[serde(default)]
    pub delta: Option<Value>,
    /// The response of `response.created`, `response.completed` and similar events.
    #[serde(default)]
    pub response: Option<ResponseObject>,
    /// The rest of the event.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ResponseStreamEvent {
    /// The text delta when this is a `response.output_text.delta` event.
    #[must_use]
    pub fn text_delta(&self) -> Option<&str> {
        if self.kind == "response.output_text.delta" {
            self.delta.as_ref()?.as_str()
        } else {
            None
        }
    }
}
