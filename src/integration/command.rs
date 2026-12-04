use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use ::laravel::config::{Section, app::App};
use ::laravel::console::{Console, command};

const ENV_KEYS: &str = "OPENAI_API_KEY=\nOPENAI_ORGANIZATION=\n";

/// What happened to one environment file.
#[derive(Debug, PartialEq, Eq)]
enum EnvOutcome {
    Added,
    AlreadyThere,
    Missing,
    Failed,
}

/// Append the blank OpenAI variables to `path` unless it already mentions `OPENAI_API_KEY`.
fn add_env_keys(path: &Path) -> EnvOutcome {
    let Ok(content) = fs::read_to_string(path) else {
        return EnvOutcome::Missing;
    };

    if content.contains("OPENAI_API_KEY") {
        return EnvOutcome::AlreadyThere;
    }

    let separator = if content.is_empty() || content.ends_with('\n') {
        ""
    } else {
        "\n"
    };

    let written = fs::OpenOptions::new()
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(format!("{separator}\n{ENV_KEYS}").as_bytes()));

    if written.is_ok() {
        EnvOutcome::Added
    } else {
        EnvOutcome::Failed
    }
}

/// Prepare the OpenAI client for use: add the environment variables to `.env` and `.env.example`.
///
/// Laravel Rust reads its configuration from the environment, so there is no config file to publish.
#[command("openai:install")]
pub async fn openai_install(
    /// Project directory that holds `.env`, instead of the application base path.
    #[arg(long)]
    path: Option<String>,
    console: &mut Console,
    app: Section<App>,
) -> u8 {
    let base: PathBuf = path
        .filter(|path| !path.is_empty())
        .map_or_else(|| app.base_path.clone(), PathBuf::from);

    console.info("Installing OpenAI for Laravel Rust.");
    console.new_line();

    for file in [".env", ".env.example"] {
        match add_env_keys(&base.join(file)) {
            EnvOutcome::Added => console.line(format!(
                "{file}: OPENAI_API_KEY and OPENAI_ORGANIZATION variables added."
            )),
            EnvOutcome::AlreadyThere => console.line(format!("{file}: variables already exist.")),
            EnvOutcome::Missing => console.line(format!("{file}: file not found, skipped.")),
            EnvOutcome::Failed => console.line(format!("{file}: file is not writable.")),
        }
    }

    console.new_line();
    console.line("Repository: https://github.com/ozkanozcan/laravel-openai-rust");
    console.line("OpenAI API reference: https://platform.openai.com/docs/api-reference");
    console.new_line();
    console.info("Open your .env and add your OpenAI API key and organization id.");

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_keys_once() {
        let dir = std::env::temp_dir().join(format!("laravel-openai-env-{}", std::process::id()));
        let file = dir.join(".env");

        assert!(fs::create_dir_all(&dir).is_ok());
        assert!(fs::write(&file, "APP_NAME=Test").is_ok());

        assert_eq!(add_env_keys(&file), EnvOutcome::Added);
        assert_eq!(add_env_keys(&file), EnvOutcome::AlreadyThere);
        assert_eq!(add_env_keys(&dir.join("missing")), EnvOutcome::Missing);

        let content = fs::read_to_string(&file).unwrap_or_default();

        assert_eq!(content, "APP_NAME=Test\n\nOPENAI_API_KEY=\nOPENAI_ORGANIZATION=\n");

        let _ = fs::remove_dir_all(&dir);
    }
}
