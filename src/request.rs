//! Internal request description shared by the HTTP transport and the fake.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verb {
    Get,
    Post,
    Delete,
}

impl Verb {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Delete => "DELETE",
        }
    }
}

/// A file sent in a multipart request: audio to transcribe, an image to edit, a file to upload.
#[derive(Debug, Clone)]
pub struct FileUpload {
    pub(crate) filename: String,
    pub(crate) content: Vec<u8>,
    pub(crate) content_type: Option<String>,
}

impl FileUpload {
    /// A file with a name and its bytes.
    #[must_use]
    pub fn new(filename: impl Into<String>, content: impl Into<Vec<u8>>) -> Self {
        Self {
            filename: filename.into(),
            content: content.into(),
            content_type: None,
        }
    }

    /// Set the MIME type, for example `audio/mpeg`. Without it the type is guessed from the file name.
    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// The file name.
    #[must_use]
    pub fn filename(&self) -> &str {
        &self.filename
    }

    pub(crate) fn mime(&self) -> String {
        if let Some(content_type) = &self.content_type {
            return content_type.clone();
        }

        let extension = self
            .filename
            .rsplit_once('.')
            .map(|(_, extension)| extension.to_ascii_lowercase());

        match extension.as_deref() {
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("webp") => "image/webp",
            Some("gif") => "image/gif",
            Some("mp3" | "mpga") => "audio/mpeg",
            Some("mp4" | "m4a") => "audio/mp4",
            Some("wav") => "audio/wav",
            Some("webm") => "audio/webm",
            Some("ogg") => "audio/ogg",
            Some("flac") => "audio/flac",
            Some("json" | "jsonl") => "application/json",
            Some("txt" | "md") => "text/plain",
            Some("pdf") => "application/pdf",
            _ => "application/octet-stream",
        }
        .to_owned()
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Multipart {
    pub(crate) fields: Vec<(String, String)>,
    pub(crate) files: Vec<(String, FileUpload)>,
}

impl Multipart {
    /// Turn the form into the JSON shape recorded by the fake.
    fn as_params(&self) -> Value {
        let mut map = Map::new();

        for (name, value) in &self.fields {
            map.insert(name.clone(), Value::String(value.clone()));
        }

        for (name, file) in &self.files {
            map.insert(name.clone(), Value::String(file.filename.clone()));
        }

        Value::Object(map)
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) enum Body {
    #[default]
    None,
    Json(Value),
    Multipart(Multipart),
}

#[derive(Debug, Clone)]
pub(crate) struct Request {
    pub(crate) resource: &'static str,
    pub(crate) method: &'static str,
    pub(crate) verb: Verb,
    pub(crate) path: String,
    pub(crate) query: Vec<(String, String)>,
    pub(crate) body: Body,
    pub(crate) beta: bool,
}

impl Request {
    pub(crate) fn new(resource: &'static str, method: &'static str, verb: Verb, path: impl Into<String>) -> Self {
        Self {
            resource,
            method,
            verb,
            path: path.into(),
            query: Vec::new(),
            body: Body::None,
            beta: false,
        }
    }

    pub(crate) fn get(resource: &'static str, method: &'static str, path: impl Into<String>) -> Self {
        Self::new(resource, method, Verb::Get, path)
    }

    pub(crate) fn post(resource: &'static str, method: &'static str, path: impl Into<String>) -> Self {
        Self::new(resource, method, Verb::Post, path)
    }

    pub(crate) fn delete(resource: &'static str, method: &'static str, path: impl Into<String>) -> Self {
        Self::new(resource, method, Verb::Delete, path)
    }

    /// Mark the request as an Assistants v2 beta endpoint.
    pub(crate) fn beta(mut self) -> Self {
        self.beta = true;
        self
    }

    pub(crate) fn json(mut self, params: impl Serialize) -> Result<Self> {
        self.body = Body::Json(serde_json::to_value(params)?);
        Ok(self)
    }

    /// Set `"stream": true` on a JSON body.
    pub(crate) fn streamed(mut self) -> Self {
        match &mut self.body {
            Body::Json(Value::Object(map)) => {
                map.insert("stream".to_owned(), Value::Bool(true));
            }
            other => {
                let mut map = Map::new();
                map.insert("stream".to_owned(), Value::Bool(true));
                *other = Body::Json(Value::Object(map));
            }
        }

        self
    }

    pub(crate) fn query(mut self, params: &impl Serialize) -> Result<Self> {
        if let Value::Object(map) = serde_json::to_value(params)? {
            for (key, value) in map {
                match value {
                    Value::Null => {}
                    Value::String(text) => self.query.push((key, text)),
                    other => self.query.push((key, other.to_string())),
                }
            }
        }

        Ok(self)
    }

    pub(crate) fn multipart(mut self, form: Multipart) -> Self {
        self.body = Body::Multipart(form);
        self
    }

    /// The parameters as the fake records them.
    pub(crate) fn params(&self) -> Value {
        match &self.body {
            Body::Json(value) => value.clone(),
            Body::Multipart(form) => form.as_params(),
            Body::None => {
                let map: Map<String, Value> = self
                    .query
                    .iter()
                    .map(|(key, value)| (key.clone(), Value::String(value.clone())))
                    .collect();

                Value::Object(map)
            }
        }
    }
}

/// Percent-encode one path segment (an id) so it cannot change the request path.
pub(crate) fn segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());

    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }

    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_cannot_escape_the_path() {
        assert_eq!(segment("resp_123"), "resp_123");
        assert_eq!(segment("../x/y"), "..%2Fx%2Fy");
    }

    #[test]
    fn the_stream_flag_is_merged_into_the_body() {
        let request = Request::post("chat", "create_stream", "/chat/completions")
            .json(serde_json::json!({ "model": "m" }))
            .map(Request::streamed);

        assert_eq!(
            request.map(|request| request.params()).ok(),
            Some(serde_json::json!({ "model": "m", "stream": true }))
        );
    }

    #[test]
    fn mime_types_are_guessed_from_the_name() {
        assert_eq!(FileUpload::new("a.MP3", vec![]).mime(), "audio/mpeg");
        assert_eq!(FileUpload::new("a.bin", vec![]).mime(), "application/octet-stream");
        assert_eq!(FileUpload::new("a.bin", vec![]).content_type("x/y").mime(), "x/y");
    }
}
