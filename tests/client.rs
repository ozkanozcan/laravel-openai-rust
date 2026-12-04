//! The HTTP client against a mock server: headers, bodies, errors, retries and streaming.

use std::time::Duration;

use futures_util::StreamExt;
use laravel_openai::{ChatMessage, ChatRequest, Error, FileUpload, ListParams, OpenAI, ResponseRequest};
use serde_json::{Value, json};
use wiremock::matchers::{body_json, header, header_exists, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "sk-test-secret-key";

fn client(server: &MockServer) -> OpenAI {
    OpenAI::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .retry_delay(Duration::ZERO)
        .build()
        .expect("client")
}

fn sse(events: &[Value]) -> String {
    let mut body: String = events.iter().map(|event| format!("data: {event}\n\n")).collect();

    body.push_str("data: [DONE]\n\n");

    body
}

async fn only_request(server: &MockServer) -> Request {
    server
        .received_requests()
        .await
        .and_then(|requests| requests.into_iter().next())
        .expect("one request")
}

#[tokio::test]
async fn creating_a_response_sends_the_auth_headers_and_decodes_the_text() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/responses"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .and(header("openai-organization", "org-1"))
        .and(header("openai-project", "proj-1"))
        .and(header_exists("user-agent"))
        .and(body_json(json!({ "model": "gpt-5", "input": "Hello!" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(laravel_openai::fake::response_text("Hi there")))
        .expect(1)
        .mount(&server)
        .await;

    let openai = OpenAI::builder()
        .api_key(KEY)
        .organization("org-1")
        .project("proj-1")
        .base_url(server.uri())
        .build()
        .expect("client");

    let response = openai
        .responses()
        .create(ResponseRequest::new("gpt-5", "Hello!"))
        .await
        .expect("response");

    assert_eq!(response.output_text(), "Hi there");
    assert_eq!(response.status.as_deref(), Some("completed"));
    assert_eq!(response.usage.and_then(|usage| usage.total_tokens), Some(2));
}

#[tokio::test]
async fn a_missing_api_key_is_refused_before_any_request() {
    assert!(matches!(OpenAI::builder().build(), Err(Error::ApiKeyMissing)));
    assert!(matches!(OpenAI::with_key("  "), Err(Error::ApiKeyMissing)));
}

#[tokio::test]
async fn api_errors_carry_status_type_and_code() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "error": { "message": "Incorrect API key provided", "type": "invalid_request_error", "param": null, "code": "invalid_api_key" }
        })))
        .mount(&server)
        .await;

    let error = client(&server)
        .chat()
        .create(ChatRequest::new("gpt-4o").message(ChatMessage::user("hi")))
        .await
        .expect_err("must fail");

    assert_eq!(error.status(), Some(401));

    let Error::Api(api) = error else {
        panic!("expected an API error");
    };

    assert_eq!(api.message(), "Incorrect API key provided");
    assert_eq!(api.kind(), Some("invalid_request_error"));
    assert_eq!(api.code(), Some("invalid_api_key"));
    assert!(!api.to_string().contains(KEY));
}

#[tokio::test]
async fn transient_failures_are_retried_when_configured() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "data": [{ "id": "gpt-5", "object": "model", "created": 1, "owned_by": "openai" }]
        })))
        .mount(&server)
        .await;

    let openai = OpenAI::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .max_retries(2)
        .retry_delay(Duration::ZERO)
        .build()
        .expect("client");

    let models = openai.models().list().await.expect("models");

    assert_eq!(models.data[0].id, "gpt-5");
    assert_eq!(server.received_requests().await.map(|requests| requests.len()), Some(3));
}

#[tokio::test]
async fn without_retries_a_rate_limit_fails_at_once() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .set_body_json(json!({ "error": { "message": "slow down", "code": "rate_limit_exceeded" } })),
        )
        .mount(&server)
        .await;

    let error = client(&server).models().list().await.expect_err("must fail");

    assert_eq!(error.status(), Some(429));
    assert_eq!(server.received_requests().await.map(|requests| requests.len()), Some(1));
}

#[tokio::test]
async fn a_chat_completion_stream_yields_chunks_and_stops_at_done() {
    let server = MockServer::start().await;
    let chunk = |text: &str, finish: Value| {
        json!({ "id": "c", "object": "chat.completion.chunk", "model": "gpt-4o",
                "choices": [{ "index": 0, "delta": { "content": text }, "finish_reason": finish }] })
    };

    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(body_json(json!({
            "model": "gpt-4o", "stream": true,
            "messages": [{ "role": "user", "content": "hi" }]
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(sse(&[
                    chunk("Hel", Value::Null),
                    chunk("lo", Value::Null),
                    chunk("", json!("stop")),
                ])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let request = ChatRequest::new("gpt-4o").message(ChatMessage::user("hi"));
    let mut stream = client(&server).chat().create_stream(&request).await.expect("stream");
    let mut text = String::new();
    let mut count = 0;

    while let Some(item) = stream.next().await {
        let chunk = item.expect("chunk");

        text.push_str(chunk.delta_content().unwrap_or_default());
        count += 1;
    }

    assert_eq!(text, "Hello");
    assert_eq!(count, 3);
}

#[tokio::test]
async fn a_response_stream_exposes_text_deltas() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/responses"))
        .respond_with(ResponseTemplate::new(200).set_body_string(sse(&[
            json!({ "type": "response.created", "response": { "id": "resp_1", "object": "response", "model": "gpt-5", "output": [] } }),
            json!({ "type": "response.output_text.delta", "delta": "Hi" }),
            json!({ "type": "response.output_text.delta", "delta": "!" }),
            json!({ "type": "response.completed", "response": { "id": "resp_1", "object": "response", "model": "gpt-5", "status": "completed", "output": [] } }),
        ])))
        .mount(&server)
        .await;

    let mut stream = client(&server)
        .responses()
        .create_stream(json!({ "model": "gpt-5", "input": "x" }))
        .await
        .expect("stream");

    let mut text = String::new();
    let mut kinds = Vec::new();

    while let Some(event) = stream.next().await {
        let event = event.expect("event");

        text.push_str(event.text_delta().unwrap_or_default());
        kinds.push(event.kind);
    }

    assert_eq!(text, "Hi!");
    assert_eq!(kinds.first().map(String::as_str), Some("response.created"));
    assert_eq!(kinds.last().map(String::as_str), Some("response.completed"));
}

#[tokio::test]
async fn an_error_event_in_a_stream_is_an_api_error() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_string(sse(&[
            json!({ "error": { "message": "overloaded", "type": "server_error" } }),
        ])))
        .mount(&server)
        .await;

    let mut stream = client(&server)
        .chat()
        .create_stream(json!({ "model": "m", "messages": [] }))
        .await
        .expect("stream");

    assert!(matches!(stream.next().await, Some(Err(Error::Api(error))) if error.message() == "overloaded"));
}

#[tokio::test]
async fn transcriptions_are_sent_as_multipart() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "text": "hello world" })))
        .expect(1)
        .mount(&server)
        .await;

    let transcription = client(&server)
        .audio()
        .transcribe(
            FileUpload::new("clip.mp3", b"ID3-bytes".to_vec()),
            json!({ "model": "whisper-1", "language": "en", "timestamp_granularities": ["word", "segment"] }),
        )
        .await
        .expect("transcription");

    assert_eq!(transcription.text, "hello world");

    let request = only_request(&server).await;
    let content_type = request
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let body = String::from_utf8_lossy(&request.body).into_owned();

    assert!(content_type.starts_with("multipart/form-data"));
    assert!(body.contains("name=\"model\"") && body.contains("whisper-1"));
    assert!(body.contains("name=\"file\"; filename=\"clip.mp3\""));
    assert!(body.contains("audio/mpeg"));
    assert!(body.contains("name=\"timestamp_granularities[]\""));
}

#[tokio::test]
async fn speech_returns_the_audio_bytes() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/audio/speech"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![1_u8, 2, 3]))
        .mount(&server)
        .await;

    let audio = client(&server)
        .audio()
        .speech(json!({ "model": "tts-1", "input": "hi", "voice": "alloy" }))
        .await
        .expect("audio");

    assert_eq!(audio, vec![1, 2, 3]);
}

#[tokio::test]
async fn files_can_be_uploaded_listed_downloaded_and_deleted() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "file-1", "object": "file", "bytes": 3, "created_at": 1, "filename": "data.jsonl", "purpose": "fine-tune"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files"))
        .and(query_param("purpose", "fine-tune"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "data": [{ "id": "file-1", "filename": "data.jsonl", "purpose": "fine-tune", "bytes": 3, "created_at": 1 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files/file-1/content"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"a\":1}"))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "id": "file-1", "object": "file", "deleted": true })),
        )
        .mount(&server)
        .await;

    let openai = client(&server);
    let uploaded = openai
        .files()
        .upload(FileUpload::new("data.jsonl", b"{}".to_vec()), "fine-tune")
        .await
        .expect("upload");

    assert_eq!(uploaded.id, "file-1");

    let list = openai
        .files()
        .list(&json!({ "purpose": "fine-tune", "limit": 5 }))
        .await
        .expect("list");

    assert_eq!(list.data[0].filename, "data.jsonl");
    assert_eq!(openai.files().download("file-1").await.expect("content"), b"{\"a\":1}");
    assert!(openai.files().delete("file-1").await.expect("deleted").deleted);
}

#[tokio::test]
async fn assistant_resources_send_the_beta_header_and_nest_their_paths() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/threads/thread_1/runs"))
        .and(header("openai-beta", "assistants=v2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "run_1", "status": "queued" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/vector_stores/vs_1/files"))
        .and(header("openai-beta", "assistants=v2"))
        .and(query_param("limit", "2"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "object": "list", "data": [], "has_more": false })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let openai = client(&server);
    let run = openai
        .threads()
        .runs()
        .create("thread_1", json!({ "assistant_id": "asst_1" }))
        .await
        .expect("run");

    assert_eq!(run["status"], "queued");

    let files = openai
        .vector_stores()
        .files()
        .list("vs_1", &ListParams::new().limit(2))
        .await
        .expect("files");

    assert!(files.data.is_empty());
}

#[tokio::test]
async fn ids_cannot_change_the_request_path() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/models/..%2Fadmin"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "no such model" } })))
        .expect(1)
        .mount(&server)
        .await;

    let error = client(&server)
        .models()
        .retrieve("../admin")
        .await
        .expect_err("must fail");

    assert_eq!(error.status(), Some(404));
}

#[tokio::test]
async fn embeddings_decode_vectors() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/embeddings"))
        .and(body_json(
            json!({ "model": "text-embedding-3-small", "input": ["a", "b"], "dimensions": 2 }),
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(laravel_openai::fake::embeddings(&[vec![0.5, 1.0], vec![2.0, 3.0]])),
        )
        .mount(&server)
        .await;

    let response = client(&server)
        .embeddings()
        .create(laravel_openai::EmbeddingRequest::inputs("text-embedding-3-small", ["a", "b"]).dimensions(2))
        .await
        .expect("embeddings");

    assert_eq!(response.data.len(), 2);
    assert_eq!(response.data[1].embedding, vec![2.0, 3.0]);
}

#[tokio::test]
async fn the_key_never_appears_in_a_transport_error_or_debug_output() {
    let openai = OpenAI::builder()
        .api_key(KEY)
        .base_url("http://127.0.0.1:1")
        .timeout(Duration::from_secs(2))
        .build()
        .expect("client");

    let error = openai.models().list().await.expect_err("nothing listens there");
    let text = format!("{error} {error:?} {openai:?}");

    assert!(matches!(error, Error::Http(_)));
    assert!(!text.contains(KEY));
    assert!(!text.contains("127.0.0.1:1/"));
}

#[tokio::test]
async fn an_empty_body_decodes_as_a_null_json_value() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/batches/b_1/cancel"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;

    assert_eq!(client(&server).batches().cancel("b_1").await.expect("ok"), Value::Null);
}
