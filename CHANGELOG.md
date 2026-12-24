# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-04

### Added

- `OpenAI` client with `ClientBuilder` (API key, organization, project, base URL, timeout, connect timeout,
  retries with `Retry-After`, extra headers). The key never appears in errors, logs or `Debug`.
- Resources: `responses`, `chat`, `completions`, `embeddings`, `models`, `moderations`, `images`, `audio`, `files`,
  `fine_tuning`, `batches`, `assistants`, `threads` (`messages`, `runs` with steps), `vector_stores` (`files`,
  `file_batches`, `search`) and `conversations`.
- Streaming (server-sent events) for responses, chat completions, completions and runs.
- Typed answers with `output_text()`, `content()` and `delta_content()` helpers, optional request builders.
- `OpenAI::fake([...])` with `assert_sent`, `assert_sent_times`, `assert_not_sent` and `assert_nothing_sent`.
- Laravel Rust integration behind the `laravel` feature: `OpenAIConfig` section (same environment variables as the
  PHP package), `OpenAIServiceProvider`, `openai()` container helper and the `openai:install` command.
