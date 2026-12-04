//! Server-sent events parsing for streamed responses.

/// One dispatched server-sent event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SseEvent {
    /// The `event:` name, when the server sent one.
    pub event: Option<String>,
    /// The joined `data:` lines.
    pub data: String,
}

/// An incremental parser: feed it chunks as they arrive, it returns the events that completed.
#[derive(Debug, Default)]
pub struct SseParser {
    buffer: Vec<u8>,
    event: Option<String>,
    data: Vec<String>,
}

impl SseParser {
    /// A new parser.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed a chunk and return the events that are now complete.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<SseEvent> {
        self.buffer.extend_from_slice(chunk);

        let mut events = Vec::new();

        while let Some(position) = self.buffer.iter().position(|byte| *byte == b'\n') {
            let mut line: Vec<u8> = self.buffer.drain(..=position).collect();

            line.pop();

            if line.last() == Some(&b'\r') {
                line.pop();
            }

            let line = String::from_utf8_lossy(&line).into_owned();

            if let Some(event) = self.line(&line) {
                events.push(event);
            }
        }

        events
    }

    /// Dispatch an event left pending when the stream ended without a blank line.
    pub fn finish(&mut self) -> Option<SseEvent> {
        if !self.buffer.is_empty() {
            let line = String::from_utf8_lossy(&std::mem::take(&mut self.buffer)).into_owned();

            if let Some(event) = self.line(line.trim_end_matches('\r')) {
                return Some(event);
            }
        }

        self.dispatch()
    }

    fn line(&mut self, line: &str) -> Option<SseEvent> {
        if line.is_empty() {
            return self.dispatch();
        }

        if line.starts_with(':') {
            return None;
        }

        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);

        match field {
            "event" => self.event = Some(value.to_owned()),
            "data" => self.data.push(value.to_owned()),
            _ => {}
        }

        None
    }

    fn dispatch(&mut self) -> Option<SseEvent> {
        if self.data.is_empty() {
            self.event = None;

            return None;
        }

        Some(SseEvent {
            event: self.event.take(),
            data: std::mem::take(&mut self.data).join("\n"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_events_split_across_chunks() {
        let mut parser = SseParser::new();

        assert!(parser.push(b"data: {\"a\"").is_empty());

        let events = parser.push(b":1}\n\ndata: [DONE]\n\n");

        assert_eq!(events.len(), 2);
        assert_eq!(events[0].data, "{\"a\":1}");
        assert_eq!(events[1].data, "[DONE]");
    }

    #[test]
    fn handles_crlf_names_comments_and_multiline_data() {
        let mut parser = SseParser::new();
        let events = parser.push(b": ping\r\nevent: response.created\r\ndata: one\r\ndata: two\r\n\r\n");

        assert_eq!(
            events,
            vec![SseEvent {
                event: Some("response.created".into()),
                data: "one\ntwo".into()
            }]
        );
    }

    #[test]
    fn finish_flushes_a_pending_event() {
        let mut parser = SseParser::new();

        assert!(parser.push(b"data: last").is_empty());
        assert_eq!(parser.finish().map(|event| event.data).as_deref(), Some("last"));
        assert!(parser.finish().is_none());
    }
}
