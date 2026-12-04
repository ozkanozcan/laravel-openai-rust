//! A test fake for [`OpenAI`](crate::OpenAI), like `OpenAI::fake([...])` in the PHP package.
//!
//! ```
//! use laravel_openai::{OpenAI, fake, resource};
//!
//! # async fn demo() -> laravel_openai::Result<()> {
//! let openai = OpenAI::fake([fake::response_text("awesome!")]);
//!
//! let response = openai.responses().create(serde_json::json!({ "model": "gpt-5", "input": "PHP is " })).await?;
//!
//! assert_eq!(response.output_text(), "awesome!");
//! openai.assert_sent(resource::RESPONSES, |request| request.params["model"] == "gpt-5");
//! # Ok(()) }
//! ```

use std::collections::VecDeque;
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::error::ApiError;

/// A queued fake answer.
#[derive(Debug, Clone)]
pub enum FakeResponse {
    /// A JSON body.
    Json(Value),
    /// A raw body, for text to speech and file contents.
    Bytes(Vec<u8>),
    /// The events of a streamed response, in order.
    Stream(Vec<Value>),
    /// An API error.
    Error(ApiError),
}

impl FakeResponse {
    /// A JSON body.
    #[must_use]
    pub fn json(value: Value) -> Self {
        Self::Json(value)
    }

    /// A raw body.
    #[must_use]
    pub fn bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self::Bytes(bytes.into())
    }

    /// A streamed response made of these events.
    #[must_use]
    pub fn stream(events: impl IntoIterator<Item = Value>) -> Self {
        Self::Stream(events.into_iter().collect())
    }

    /// An API error with a status and a message.
    #[must_use]
    pub fn error(status: u16, message: impl Into<String>) -> Self {
        Self::Error(ApiError::new(status, message))
    }
}

impl From<Value> for FakeResponse {
    fn from(value: Value) -> Self {
        Self::Json(value)
    }
}

impl From<ApiError> for FakeResponse {
    fn from(error: ApiError) -> Self {
        Self::Error(error)
    }
}

/// A request the fake received, for assertions.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedRequest {
    /// The resource, one of the [`resource`](crate::resource) constants such as `"responses"`.
    pub resource: &'static str,
    /// The method on the resource, such as `"create"` or `"create_stream"`.
    pub method: &'static str,
    /// The HTTP verb.
    pub http_method: &'static str,
    /// The request path below the base URL, such as `/chat/completions`.
    pub path: String,
    /// The JSON body, the query as an object, or the multipart fields and file names.
    pub params: Value,
}

#[derive(Debug, Default)]
pub(crate) struct FakeState {
    queue: Mutex<VecDeque<FakeResponse>>,
    recorded: Mutex<Vec<RecordedRequest>>,
}

impl FakeState {
    pub(crate) fn new(responses: impl IntoIterator<Item = FakeResponse>) -> Self {
        Self {
            queue: Mutex::new(responses.into_iter().collect()),
            recorded: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn push(&self, response: FakeResponse) {
        if let Ok(mut queue) = self.queue.lock() {
            queue.push_back(response);
        }
    }

    pub(crate) fn record(&self, request: RecordedRequest) {
        if let Ok(mut recorded) = self.recorded.lock() {
            recorded.push(request);
        }
    }

    pub(crate) fn next(&self) -> Option<FakeResponse> {
        self.queue.lock().ok()?.pop_front()
    }

    pub(crate) fn recorded(&self) -> Vec<RecordedRequest> {
        self.recorded
            .lock()
            .map(|recorded| recorded.clone())
            .unwrap_or_default()
    }

    pub(crate) fn remaining(&self) -> usize {
        self.queue.lock().map(|queue| queue.len()).unwrap_or_default()
    }
}

/// A Responses API answer whose output text is `text`, like `CreateResponse::fake([...])`.
#[must_use]
pub fn response_text(text: &str) -> Value {
    json!({
        "id": "resp_fake",
        "object": "response",
        "created_at": 1_700_000_000,
        "status": "completed",
        "model": "gpt-5",
        "output": [{
            "id": "msg_fake",
            "type": "message",
            "status": "completed",
            "role": "assistant",
            "content": [{ "type": "output_text", "text": text, "annotations": [] }]
        }],
        "usage": { "input_tokens": 1, "output_tokens": 1, "total_tokens": 2 }
    })
}

/// A chat completion answer whose first choice says `text`.
#[must_use]
pub fn chat_text(text: &str) -> Value {
    json!({
        "id": "chatcmpl-fake",
        "object": "chat.completion",
        "created": 1_700_000_000,
        "model": "gpt-4o",
        "choices": [{
            "index": 0,
            "message": { "role": "assistant", "content": text },
            "finish_reason": "stop"
        }],
        "usage": { "prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2 }
    })
}

/// The events of a streamed chat completion that spell out `parts`, ending with a stop event.
#[must_use]
pub fn chat_stream(parts: &[&str]) -> FakeResponse {
    let mut events: Vec<Value> = parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            json!({
                "id": "chatcmpl-fake",
                "object": "chat.completion.chunk",
                "created": 1_700_000_000,
                "model": "gpt-4o",
                "choices": [{
                    "index": 0,
                    "delta": if index == 0 { json!({ "role": "assistant", "content": part }) } else { json!({ "content": part }) },
                    "finish_reason": null
                }]
            })
        })
        .collect();

    events.push(json!({
        "id": "chatcmpl-fake",
        "object": "chat.completion.chunk",
        "created": 1_700_000_000,
        "model": "gpt-4o",
        "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }]
    }));

    FakeResponse::Stream(events)
}

/// An embeddings answer with one vector per input.
#[must_use]
pub fn embeddings(vectors: &[Vec<f32>]) -> Value {
    json!({
        "object": "list",
        "model": "text-embedding-3-small",
        "data": vectors.iter().enumerate().map(|(index, vector)| json!({
            "object": "embedding", "index": index, "embedding": vector
        })).collect::<Vec<_>>(),
        "usage": { "prompt_tokens": 1, "total_tokens": 1 }
    })
}
