//! The test fake, mirroring PHP `OpenAI::fake([...])` and its assertions.

use futures_util::StreamExt;
use laravel_openai::{ApiError, ChatMessage, ChatRequest, Error, FakeResponse, FileUpload, OpenAI, fake, resource};
use serde_json::json;

#[tokio::test]
async fn answers_come_back_in_the_order_they_were_queued() {
    let openai = OpenAI::fake([fake::response_text("first"), fake::response_text("second")]);

    let first = openai
        .responses()
        .create(json!({ "model": "gpt-5", "input": "a" }))
        .await
        .expect("first");
    let second = openai
        .responses()
        .create(json!({ "model": "gpt-5", "input": "b" }))
        .await
        .expect("second");

    assert_eq!(first.output_text(), "first");
    assert_eq!(second.output_text(), "second");
    assert_eq!(openai.remaining_responses(), 0);
}

#[tokio::test]
async fn assertions_see_the_resource_method_and_parameters() {
    let openai = OpenAI::fake([fake::response_text("PHP is awesome!")]);

    openai
        .responses()
        .create(json!({ "model": "gpt-5", "input": "PHP is " }))
        .await
        .expect("response");

    openai.assert_sent(resource::RESPONSES, |request| {
        request.method == "create" && request.params["model"] == "gpt-5" && request.params["input"] == "PHP is "
    });
    openai.assert_sent_times(resource::RESPONSES, 1..=1, |_| true);
    openai.assert_not_sent(resource::CHAT, |_| true);
    openai.assert_not_sent(resource::RESPONSES, |request| request.params["model"] == "other");

    let recorded = openai.recorded();

    assert_eq!(recorded[0].http_method, "POST");
    assert_eq!(recorded[0].path, "/responses");
}

#[tokio::test]
#[should_panic(expected = "unexpected OpenAI requests")]
async fn assert_nothing_sent_fails_after_a_request() {
    let openai = OpenAI::fake([fake::chat_text("x")]);

    openai
        .chat()
        .create(ChatRequest::new("gpt-4o").message(ChatMessage::user("hi")))
        .await
        .expect("chat");

    openai.assert_nothing_sent();
}

#[tokio::test]
async fn nothing_sent_passes_on_a_fresh_fake() {
    let openai = OpenAI::fake(Vec::<FakeResponse>::new());

    openai.assert_nothing_sent();
}

#[tokio::test]
#[should_panic(expected = "expected")]
async fn assert_sent_fails_when_nothing_matches() {
    let openai = OpenAI::fake(Vec::<FakeResponse>::new());

    openai.assert_sent(resource::CHAT, |_| true);
}

#[tokio::test]
async fn running_out_of_answers_is_an_error_and_the_request_is_still_recorded() {
    let openai = OpenAI::fake(Vec::<FakeResponse>::new());

    let error = openai.models().list().await.expect_err("no answer queued");

    assert!(matches!(&error, Error::Fake(message) if message.contains("models::list")));
    openai.assert_sent(resource::MODELS, |request| request.method == "list");
}

#[tokio::test]
async fn a_fake_can_answer_with_an_api_error() {
    let openai = OpenAI::fake([FakeResponse::from(
        ApiError::new(429, "rate limited").with_code("rate_limit_exceeded"),
    )]);

    let error = openai.models().list().await.expect_err("rate limited");

    assert_eq!(error.status(), Some(429));
}

#[tokio::test]
async fn fake_streams_replay_their_events() {
    let openai = OpenAI::fake([fake::chat_stream(&["Hel", "lo"])]);

    let mut stream = openai
        .chat()
        .create_stream(ChatRequest::new("gpt-4o").message(ChatMessage::user("hi")))
        .await
        .expect("stream");

    let mut text = String::new();

    while let Some(chunk) = stream.next().await {
        text.push_str(chunk.expect("chunk").delta_content().unwrap_or_default());
    }

    assert_eq!(text, "Hello");
    openai.assert_sent(resource::CHAT, |request| {
        request.method == "create_stream" && request.params["stream"] == true
    });
}

#[tokio::test]
async fn fake_bytes_serve_speech_and_file_downloads() {
    let openai = OpenAI::fake([
        FakeResponse::bytes(vec![9_u8, 8]),
        FakeResponse::bytes(b"file".to_vec()),
    ]);

    assert_eq!(
        openai
            .audio()
            .speech(json!({ "model": "tts-1", "input": "x", "voice": "alloy" }))
            .await
            .expect("speech"),
        vec![9, 8]
    );
    assert_eq!(openai.files().download("file-1").await.expect("content"), b"file");
}

#[tokio::test]
async fn multipart_requests_are_recorded_with_fields_and_file_names() {
    let openai = OpenAI::fake([json!({ "text": "hi" })]);

    openai
        .audio()
        .transcribe(FileUpload::new("clip.wav", vec![0_u8]), json!({ "model": "whisper-1" }))
        .await
        .expect("transcription");

    openai.assert_sent(resource::AUDIO, |request| {
        request.method == "transcribe" && request.params["model"] == "whisper-1" && request.params["file"] == "clip.wav"
    });
}

#[tokio::test]
async fn a_queued_response_can_be_added_later() {
    let openai = OpenAI::fake(Vec::<FakeResponse>::new());

    openai.push_response(json!({ "id": "file-1", "filename": "a.txt" }));

    assert_eq!(openai.files().retrieve("file-1").await.expect("file").filename, "a.txt");
}

#[tokio::test]
async fn clones_share_the_same_fake() {
    let openai = OpenAI::fake([fake::chat_text("x")]);
    let clone = openai.clone();

    clone
        .chat()
        .create(json!({ "model": "m", "messages": [] }))
        .await
        .expect("chat");

    openai.assert_sent(resource::CHAT, |_| true);
    assert!(openai.is_fake());
}
