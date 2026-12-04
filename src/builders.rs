//! Optional typed request builders. Every endpoint also accepts a plain `serde_json::json!` object.

use serde::Serialize;
use serde_json::{Map, Value, json};

/// Cursor pagination parameters shared by the list endpoints.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListParams {
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// `asc` or `desc`, by creation time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Return items after this id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Return items before this id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl ListParams {
    /// No parameters.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the page size.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the order, `asc` or `desc`.
    #[must_use]
    pub fn order(mut self, order: impl Into<String>) -> Self {
        self.order = Some(order.into());
        self
    }

    /// Continue after this id.
    #[must_use]
    pub fn after(mut self, id: impl Into<String>) -> Self {
        self.after = Some(id.into());
        self
    }

    /// Continue before this id.
    #[must_use]
    pub fn before(mut self, id: impl Into<String>) -> Self {
        self.before = Some(id.into());
        self
    }
}

/// A chat message for [`ChatRequest`].
#[derive(Debug, Clone, Serialize)]
pub struct ChatMessage {
    /// `system`, `developer`, `user`, `assistant` or `tool`.
    pub role: String,
    /// The text, or an array of content parts for images and audio.
    pub content: Value,
    /// Required on `tool` messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    /// A message with a role and text.
    #[must_use]
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: Value::String(content.into()),
            tool_call_id: None,
        }
    }

    /// A `system` message.
    #[must_use]
    pub fn system(content: impl Into<String>) -> Self {
        Self::new("system", content)
    }

    /// A `developer` message.
    #[must_use]
    pub fn developer(content: impl Into<String>) -> Self {
        Self::new("developer", content)
    }

    /// A `user` message.
    #[must_use]
    pub fn user(content: impl Into<String>) -> Self {
        Self::new("user", content)
    }

    /// An `assistant` message.
    #[must_use]
    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new("assistant", content)
    }

    /// A `tool` message answering a tool call.
    #[must_use]
    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            tool_call_id: Some(tool_call_id.into()),
            ..Self::new("tool", content)
        }
    }

    /// A `user` message with content parts, for images and audio.
    #[must_use]
    pub fn user_parts(parts: Vec<Value>) -> Self {
        Self {
            role: "user".to_owned(),
            content: Value::Array(parts),
            tool_call_id: None,
        }
    }
}

macro_rules! option_setters {
    ($($(#[$doc:meta])* $name:ident: $type:ty),* $(,)?) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub fn $name(mut self, value: $type) -> Self {
                self.params.insert(stringify!($name).to_owned(), json!(value));
                self
            }
        )*
    };
}

/// Parameters of `POST /chat/completions`.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct ChatRequest {
    params: Map<String, Value>,
}

impl ChatRequest {
    /// A request for `model` with no messages yet.
    #[must_use]
    pub fn new(model: impl Into<String>) -> Self {
        let mut params = Map::new();

        params.insert("model".to_owned(), Value::String(model.into()));
        params.insert("messages".to_owned(), Value::Array(Vec::new()));

        Self { params }
    }

    /// Append a message.
    #[must_use]
    pub fn message(mut self, message: ChatMessage) -> Self {
        if let Some(Value::Array(messages)) = self.params.get_mut("messages") {
            messages.push(json!(message));
        }

        self
    }

    /// Set any parameter, such as `tools`, `response_format` or `reasoning_effort`.
    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: Value) -> Self {
        self.params.insert(key.into(), value);
        self
    }

    option_setters! {
        /// Sampling temperature.
        temperature: f32,
        /// Nucleus sampling.
        top_p: f32,
        /// Upper bound of generated tokens, including reasoning tokens.
        max_completion_tokens: u32,
        /// A stable end-user identifier.
        user: String,
        /// Number of choices.
        n: u32,
    }
}

/// Parameters of `POST /responses`.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct ResponseRequest {
    params: Map<String, Value>,
}

impl ResponseRequest {
    /// A request for `model` with a text input.
    #[must_use]
    pub fn new(model: impl Into<String>, input: impl Into<String>) -> Self {
        let mut params = Map::new();

        params.insert("model".to_owned(), Value::String(model.into()));
        params.insert("input".to_owned(), Value::String(input.into()));

        Self { params }
    }

    /// Replace the input with structured items.
    #[must_use]
    pub fn input_items(mut self, items: Vec<Value>) -> Self {
        self.params.insert("input".to_owned(), Value::Array(items));
        self
    }

    /// System-level instructions.
    #[must_use]
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.params
            .insert("instructions".to_owned(), Value::String(instructions.into()));
        self
    }

    /// Continue a stored conversation from this response id.
    #[must_use]
    pub fn previous_response_id(mut self, id: impl Into<String>) -> Self {
        self.params
            .insert("previous_response_id".to_owned(), Value::String(id.into()));
        self
    }

    /// Set any parameter, such as `tools`, `reasoning` or `text`.
    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: Value) -> Self {
        self.params.insert(key.into(), value);
        self
    }

    option_setters! {
        /// Sampling temperature.
        temperature: f32,
        /// Upper bound of generated tokens.
        max_output_tokens: u32,
        /// Whether to store the response.
        store: bool,
    }
}

/// Parameters of `POST /embeddings`.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct EmbeddingRequest {
    params: Map<String, Value>,
}

impl EmbeddingRequest {
    /// Embed one text.
    #[must_use]
    pub fn new(model: impl Into<String>, input: impl Into<String>) -> Self {
        let mut params = Map::new();

        params.insert("model".to_owned(), Value::String(model.into()));
        params.insert("input".to_owned(), Value::String(input.into()));

        Self { params }
    }

    /// Embed several texts in one call.
    #[must_use]
    pub fn inputs<I, S>(model: impl Into<String>, inputs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut request = Self::new(model, "");

        request.params.insert(
            "input".to_owned(),
            Value::Array(inputs.into_iter().map(|input| Value::String(input.into())).collect()),
        );

        request
    }

    /// Ask for a shorter vector (the `text-embedding-3` models).
    #[must_use]
    pub fn dimensions(mut self, dimensions: u32) -> Self {
        self.params.insert("dimensions".to_owned(), json!(dimensions));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_requests_serialize_like_the_php_arrays() {
        let request = ChatRequest::new("gpt-4o")
            .message(ChatMessage::system("be brief"))
            .message(ChatMessage::user("hi"))
            .temperature(0.5);

        let value = serde_json::to_value(&request).unwrap_or_default();

        assert_eq!(value["model"], "gpt-4o");
        assert_eq!(value["messages"][1], json!({ "role": "user", "content": "hi" }));
        assert_eq!(value["temperature"], 0.5);
    }

    #[test]
    fn list_params_skip_unset_fields() {
        let value = serde_json::to_value(ListParams::new().limit(5).after("x")).unwrap_or_default();

        assert_eq!(value, json!({ "limit": 5, "after": "x" }));
    }
}
