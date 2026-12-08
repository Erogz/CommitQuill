use std::fmt;
use std::time::Duration;

use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Ollama,
    LmStudio,
    Jan,
    KoboldCpp,
    LlamaCpp,
}

impl Provider {
    pub const ALL: [Provider; 5] = [
        Provider::Ollama,
        Provider::LmStudio,
        Provider::Jan,
        Provider::KoboldCpp,
        Provider::LlamaCpp,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Provider::Ollama => "ollama",
            Provider::LmStudio => "lmstudio",
            Provider::Jan => "jan",
            Provider::KoboldCpp => "koboldcpp",
            Provider::LlamaCpp => "llamacpp",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        Provider::ALL
            .into_iter()
            .find(|provider| provider.id() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Ollama => "Ollama",
            Provider::LmStudio => "LM Studio",
            Provider::Jan => "Jan",
            Provider::KoboldCpp => "KoboldCpp",
            Provider::LlamaCpp => "llama.cpp",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Provider::Ollama => "https://ollama.com/download",
            Provider::LmStudio => "https://lmstudio.ai/download",
            Provider::Jan => "https://jan.ai/download",
            Provider::KoboldCpp => "https://github.com/LostRuins/koboldcpp/releases/latest",
            Provider::LlamaCpp => "https://github.com/ggml-org/llama.cpp/releases/latest",
        }
    }

    fn openai_base(self) -> Option<&'static str> {
        match self {
            Provider::Ollama => None,
            Provider::LmStudio => Some("http://127.0.0.1:1234/v1"),
            Provider::Jan => Some("http://127.0.0.1:1337/v1"),
            Provider::KoboldCpp => Some("http://127.0.0.1:5001/v1"),
            Provider::LlamaCpp => Some("http://127.0.0.1:8080/v1"),
        }
    }

    fn start_hint(self) -> &'static str {
        match self {
            Provider::Ollama => "Start it with: ollama serve",
            Provider::LmStudio => "Start the local server in LM Studio.",
            Provider::Jan => "Start the local API server in Jan.",
            Provider::KoboldCpp => "Open KoboldCpp with a model loaded.",
            Provider::LlamaCpp => "Start llama-server with a model loaded.",
        }
    }
}

#[derive(Debug)]
pub enum LlmError {
    Unavailable(Provider),
    ModelMissing(Provider, String),
    Timeout(Provider),
    Rejected(Provider, String),
    NeedsKey(Provider),
    Empty(Provider),
    BadResponse(Provider, String),
}

impl fmt::Display for LlmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(provider) => {
                write!(f, "{} is not running. {}", provider.label(), provider.start_hint())
            }
            Self::ModelMissing(provider, model) => match provider {
                Provider::Ollama => write!(
                    f,
                    "Model '{model}' is not installed. Run: ollama pull {model}"
                ),
                _ => write!(
                    f,
                    "Model '{model}' is not installed in {}. Load it there.",
                    provider.label()
                ),
            },
            Self::Timeout(provider) => {
                write!(f, "{} did not respond in time.", provider.label())
            }
            Self::Rejected(provider, message) => {
                write!(f, "{} rejected the request. {message}", provider.label())
            }
            Self::NeedsKey(provider) => write!(
                f,
                "{} requires an API key. Turn off the server password.",
                provider.label()
            ),
            Self::Empty(provider) => {
                write!(f, "{} returned an empty message.", provider.label())
            }
            Self::BadResponse(provider, message) => write!(
                f,
                "{} returned an unexpected response: {message}",
                provider.label()
            ),
        }
    }
}

impl std::error::Error for LlmError {}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .build(),
    )
}

fn map_http_error(provider: Provider, model: Option<&str>, error: ureq::Error) -> LlmError {
    match error {
        ureq::Error::StatusCode(404) => match model {
            Some(model) => LlmError::ModelMissing(provider, model.to_string()),
            None => LlmError::Unavailable(provider),
        },
        ureq::Error::StatusCode(401 | 403) => LlmError::NeedsKey(provider),
        ureq::Error::StatusCode(code) => LlmError::Rejected(
            provider,
            format!(
                "HTTP {code}. If the diff is large, raise the context size in {}.",
                provider.label()
            ),
        ),
        ureq::Error::Timeout(_) => LlmError::Timeout(provider),
        _ => LlmError::Unavailable(provider),
    }
}

pub fn models(provider: Provider) -> Result<Vec<String>, LlmError> {
    match provider.openai_base() {
        Some(base) => openai_models_at(provider, base),
        None => ollama_models(),
    }
}

pub fn complete(
    provider: Provider,
    model: &str,
    system: &str,
    user: &str,
) -> Result<String, LlmError> {
    match provider.openai_base() {
        Some(base) => openai_complete_at(provider, base, model, system, user),
        None => ollama_complete(model, system, user),
    }
}

pub fn detect(selected: &str) -> Option<(Provider, Vec<String>)> {
    let running = Provider::ALL
        .into_iter()
        .filter_map(|provider| models(provider).ok().map(|models| (provider, models)))
        .collect::<Vec<_>>();

    choose(running, selected)
}

fn choose(
    mut running: Vec<(Provider, Vec<String>)>,
    selected: &str,
) -> Option<(Provider, Vec<String>)> {
    if running.is_empty() {
        return None;
    }

    if let Some(index) = running
        .iter()
        .position(|(_, models)| models.iter().any(|model| model == selected))
    {
        return Some(running.remove(index));
    }

    if let Some(index) = running
        .iter()
        .position(|(provider, models)| *provider == Provider::Ollama && !models.is_empty())
    {
        return Some(running.remove(index));
    }

    if let Some(index) = running.iter().position(|(_, models)| !models.is_empty()) {
        return Some(running.remove(index));
    }

    running.into_iter().next()
}

fn ollama_binary() -> &'static str {
    if cfg!(windows) { "ollama.exe" } else { "ollama" }
}

fn find_in_paths(
    paths: impl Iterator<Item = std::path::PathBuf>,
    name: &str,
) -> Option<std::path::PathBuf> {
    paths
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}

/// Only Ollama can be started from here. The other servers are GUI apps or need
/// a model path on the command line, so they keep their start hints.
pub fn can_start(provider: Provider) -> bool {
    provider == Provider::Ollama && ollama_on_path()
}

fn ollama_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        find_in_paths(std::env::split_paths(&paths), ollama_binary()).is_some()
    })
}

pub fn start(provider: Provider) -> bool {
    if provider != Provider::Ollama {
        return false;
    }

    let mut command = std::process::Command::new(ollama_binary());
    command.arg("serve");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    // shortcut: the child is never reaped, so a stopped server stays a zombie
    // until CommitQuill exits. Revisit if that shows up in ps.
    command.spawn().is_ok()
}

fn ollama_models() -> Result<Vec<String>, LlmError> {
    let mut response = agent(Duration::from_secs(5))
        .get("http://127.0.0.1:11434/api/tags")
        .call()
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => LlmError::Timeout(Provider::Ollama),
            _ => LlmError::Unavailable(Provider::Ollama),
        })?;

    let body: Value = response.body_mut().read_json().map_err(|error| {
        LlmError::BadResponse(Provider::Ollama, error.to_string())
    })?;

    let mut names = body["models"]
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model["name"].as_str())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    names.sort();
    Ok(names)
}

fn ollama_complete(model: &str, system: &str, user: &str) -> Result<String, LlmError> {
    let payload = json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user }
        ],
        "options": { "temperature": 0.2, "num_ctx": 16384 }
    });

    let mut response = agent(Duration::from_secs(120))
        .post("http://127.0.0.1:11434/api/chat")
        .send_json(&payload)
        .map_err(|error| map_http_error(Provider::Ollama, Some(model), error))?;

    let body: Value = response.body_mut().read_json().map_err(|error| {
        LlmError::BadResponse(Provider::Ollama, error.to_string())
    })?;

    let content = body["message"]["content"].as_str().unwrap_or("").trim();

    if content.is_empty() {
        return Err(LlmError::Empty(Provider::Ollama));
    }

    Ok(content.to_string())
}

fn openai_models_at(provider: Provider, base: &str) -> Result<Vec<String>, LlmError> {
    let mut response = agent(Duration::from_secs(5))
        .get(&format!("{base}/models"))
        .header("Authorization", "Bearer local")
        .call()
        .map_err(|error| map_http_error(provider, None, error))?;

    let body: Value = response.body_mut().read_json().map_err(|error| {
        LlmError::BadResponse(provider, error.to_string())
    })?;

    let mut names = body["data"]
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model["id"].as_str())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    names.sort();
    Ok(names)
}

fn openai_complete_at(
    provider: Provider,
    base: &str,
    model: &str,
    system: &str,
    user: &str,
) -> Result<String, LlmError> {
    let payload = json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user }
        ],
        "temperature": 0.2
    });

    let mut response = agent(Duration::from_secs(120))
        .post(&format!("{base}/chat/completions"))
        .header("Authorization", "Bearer local")
        .send_json(&payload)
        .map_err(|error| map_http_error(provider, Some(model), error))?;

    let body: Value = response.body_mut().read_json().map_err(|error| {
        LlmError::BadResponse(provider, error.to_string())
    })?;

    let content = body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .trim();

    if content.is_empty() {
        return Err(LlmError::Empty(provider));
    }

    Ok(content.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    fn serve_once(body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer);
                thread::sleep(Duration::from_millis(50));
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{address}/v1")
    }

    #[test]
    fn prefers_the_provider_that_has_the_selected_model() {
        let running = vec![
            (Provider::Ollama, vec!["qwen2.5-coder:7b".to_string()]),
            (
                Provider::LmStudio,
                vec!["qwen2.5-coder-7b-instruct".to_string()],
            ),
        ];

        let chosen = choose(running, "qwen2.5-coder-7b-instruct").expect("provider");

        assert_eq!(chosen.0, Provider::LmStudio);
    }

    #[test]
    fn prefers_ollama_when_no_provider_has_the_model() {
        let running = vec![
            (Provider::LmStudio, vec!["a".to_string()]),
            (Provider::Ollama, vec!["b".to_string()]),
        ];

        let chosen = choose(running, "missing").expect("provider");

        assert_eq!(chosen.0, Provider::Ollama);
    }

    #[test]
    fn skips_an_empty_provider_when_another_has_models() {
        let running = vec![
            (Provider::Ollama, Vec::new()),
            (Provider::Jan, vec!["a".to_string()]),
        ];

        let chosen = choose(running, "missing").expect("provider");

        assert_eq!(chosen.0, Provider::Jan);
    }

    #[test]
    fn maps_provider_ids_and_urls() {
        assert_eq!(Provider::from_id("lmstudio"), Some(Provider::LmStudio));
        assert_eq!(Provider::from_id("auto"), None);
        assert_eq!(
            Provider::LmStudio.openai_base(),
            Some("http://127.0.0.1:1234/v1")
        );
        assert!(Provider::Jan.download_url().starts_with("https://"));
    }

    #[test]
    fn finds_a_server_binary_on_the_path() {
        let directory = std::env::temp_dir().join("commitquill-find-in-paths");
        std::fs::create_dir_all(&directory).expect("temp dir");
        std::fs::write(directory.join("ollama"), b"").expect("file");

        assert_eq!(
            find_in_paths(std::iter::once(directory.clone()), "ollama"),
            Some(directory.join("ollama"))
        );
        assert_eq!(find_in_paths(std::iter::once(directory), "lm-studio"), None);
    }

    #[test]
    fn lists_openai_models() {
        let base = serve_once(r#"{"data":[{"id":"qwen2.5-coder:7b"},{"id":"llama3"}]}"#);

        let models = openai_models_at(Provider::LmStudio, &base).expect("models");

        assert_eq!(models, vec!["llama3", "qwen2.5-coder:7b"]);
    }

    #[test]
    fn reads_openai_chat_content() {
        let base = serve_once(r#"{"choices":[{"message":{"content":"feat: add coupons"}}]}"#);

        let message =
            openai_complete_at(Provider::Jan, &base, "model", "system", "user").expect("message");

        assert_eq!(message, "feat: add coupons");
    }

    #[test]
    fn reports_a_missing_model_for_404() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer);
                thread::sleep(Duration::from_millis(50));
                let _ = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
        });

        let error = openai_complete_at(
            Provider::LmStudio,
            &format!("http://{address}/v1"),
            "missing",
            "system",
            "user",
        )
        .expect_err("error");

        let message = error.to_string();
        assert!(message.contains("not installed"), "{message}");
    }
}
