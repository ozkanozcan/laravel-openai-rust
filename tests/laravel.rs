//! The Laravel Rust integration: provider, config section, container, fake swap and `openai:install`.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_openai::{OpenAI, OpenAIConfig, OpenAIServiceProvider, fake, resource};
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "sk-test-key-123";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(OpenAIServiceProvider);
        })
        .with_env("OPENAI_API_KEY", KEY)
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_client_is_resolved_from_the_container(app: Application) -> laravel::Result<()> {
    let openai = app.resolve::<OpenAI>().await;

    assert_eq!(openai.config().api_key, KEY);
    assert!(!openai.is_fake());

    Ok(())
}

#[laravel::test(app = create)]
async fn the_client_is_a_singleton(app: Application) -> laravel::Result<()> {
    let first: Arc<OpenAI> = app.resolve::<OpenAI>().await.into();
    let second: Arc<OpenAI> = app.resolve::<OpenAI>().await.into();

    assert!(Arc::ptr_eq(&first, &second));

    Ok(())
}

#[laravel::test]
async fn the_config_section_reads_the_php_environment_variables() {
    let app = configure()
        .with_envs([
            ("OPENAI_ORGANIZATION", "org-1"),
            ("OPENAI_PROJECT", "proj-1"),
            ("OPENAI_BASE_URL", "https://proxy.example/v1"),
            ("OPENAI_REQUEST_TIMEOUT", "5"),
            ("OPENAI_CONNECT_TIMEOUT", "2"),
            ("OPENAI_MAX_RETRIES", "3"),
        ])
        .create();

    let section = app.config().section::<OpenAIConfig>().clone();
    let settings = section.client_config();

    assert_eq!(settings.api_key, KEY);
    assert_eq!(settings.organization.as_deref(), Some("org-1"));
    assert_eq!(settings.project.as_deref(), Some("proj-1"));
    assert_eq!(settings.base_url, "https://proxy.example/v1");
    assert_eq!(settings.timeout.as_secs(), 5);
    assert_eq!(settings.connect_timeout.as_secs(), 2);
    assert_eq!(settings.max_retries, 3);
    assert!(!format!("{section:?}").contains(KEY));
}

#[laravel::test]
async fn the_config_section_has_the_php_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(OpenAIServiceProvider);
        })
        .create();

    let settings = app.config().section::<OpenAIConfig>().client_config();

    assert_eq!(settings.api_key, "");
    assert_eq!(settings.organization, None);
    assert_eq!(settings.project, None);
    assert_eq!(settings.base_url, "https://api.openai.com/v1");
    assert_eq!(settings.timeout.as_secs(), 30);
    assert_eq!(settings.max_retries, 0);
}

#[laravel::test]
async fn resolving_without_an_api_key_fails_like_the_php_provider() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(OpenAIServiceProvider);
        })
        .create();

    let result = app.scope(async || laravel_openai::openai().await.map(|_| ())).await;

    assert!(result.is_err_and(|error| error.to_string().contains("API Key is missing")));
}

#[laravel::test(app = create)]
async fn swapping_in_a_fake_makes_every_resolution_return_it(app: Application) -> laravel::Result<()> {
    let fake_client = OpenAI::fake([fake::response_text("faked")]);

    app.swap(fake_client.clone());

    let text = app
        .scope(async || {
            let openai = laravel_openai::openai().await?;
            let response = openai
                .responses()
                .create(json!({ "model": "gpt-5", "input": "x" }))
                .await?;

            Ok::<_, laravel::Error>(response.output_text())
        })
        .await?;

    assert_eq!(text, "faked");
    fake_client.assert_sent(resource::RESPONSES, |request| request.params["input"] == "x");

    Ok(())
}

#[laravel::test]
async fn a_real_call_through_the_container_hits_the_configured_base_url() -> laravel::Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .and(header("openai-organization", "org-9"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fake::chat_text("pong")))
        .expect(1)
        .mount(&server)
        .await;

    let app = configure()
        .with_envs([
            ("OPENAI_BASE_URL", server.uri().as_str()),
            ("OPENAI_ORGANIZATION", "org-9"),
        ])
        .create();

    let text = app
        .scope(async || {
            let openai = laravel_openai::openai().await?;
            let completion = openai
                .chat()
                .create(json!({ "model": "gpt-4o", "messages": [{ "role": "user", "content": "ping" }] }))
                .await?;

            Ok::<_, laravel::Error>(completion.content().unwrap_or_default().to_owned())
        })
        .await?;

    assert_eq!(text, "pong");

    let requests = server.received_requests().await.unwrap_or_default();
    let body: Value = serde_json::from_slice(&requests[0].body).unwrap_or_default();

    assert_eq!(body["messages"][0]["content"], "ping");

    Ok(())
}

#[laravel::test]
async fn the_install_command_adds_the_env_keys_once() {
    let dir = std::env::temp_dir().join(format!("laravel-openai-install-{}", std::process::id()));

    assert!(std::fs::create_dir_all(&dir).is_ok());
    assert!(std::fs::write(dir.join(".env"), "APP_NAME=Test\n").is_ok());

    let app = create();
    let command = format!("openai:install --path={}", dir.display());

    app.command(&command)
        .await
        .assert_successful()
        .assert_output_contains(".env: OPENAI_API_KEY and OPENAI_ORGANIZATION variables added")
        .assert_output_contains(".env.example: file not found");

    app.command(&command)
        .await
        .assert_successful()
        .assert_output_contains(".env: variables already exist");

    let content = std::fs::read_to_string(dir.join(".env")).unwrap_or_default();

    assert_eq!(content.matches("OPENAI_API_KEY").count(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}
