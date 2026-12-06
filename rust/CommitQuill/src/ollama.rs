use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub enum OllamaError {
    Unavailable,
    ModelMissing(String),
    Timeout,
    Other(String),
}

impl fmt::Display for OllamaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => write!(f, "Ollama is not running. Start it with: ollama serve"),
            Self::ModelMissing(model) => {
                write!(f, "Model '{model}' is not installed. Run: ollama pull {model}")
            }
            Self::Timeout => write!(f, "Ollama did not respond in time."),
            Self::Other(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for OllamaError {}

pub fn models() -> Result<Vec<String>, OllamaError> {
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .build(),
    );

    let mut response = agent
        .get("http://127.0.0.1:11434/api/tags")
        .call()
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => OllamaError::Timeout,
            _ => OllamaError::Unavailable,
        })?;

    let body: serde_json::Value = response
        .body_mut()
        .read_json()
        .map_err(|error| OllamaError::Other(format!("Ollama returned an unexpected response: {error}")))?;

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

pub fn complete(model: &str, system: &str, user: &str) -> Result<String, OllamaError> {
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .build(),
    );

    let payload = serde_json::json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user }
        ],
        "options": { "temperature": 0.2, "num_ctx": 16384 }
    });

    let mut response = agent
        .post("http://127.0.0.1:11434/api/chat")
        .send_json(&payload)
        .map_err(|error| match error {
            ureq::Error::StatusCode(404) => OllamaError::ModelMissing(model.to_string()),
            ureq::Error::StatusCode(code) => {
                OllamaError::Other(format!("Ollama returned HTTP {code}."))
            }
            ureq::Error::Timeout(_) => OllamaError::Timeout,
            _ => OllamaError::Unavailable,
        })?;

    let body: serde_json::Value = response
        .body_mut()
        .read_json()
        .map_err(|error| OllamaError::Other(format!("Ollama returned an unexpected response: {error}")))?;

    let content = body["message"]["content"]
        .as_str()
        .unwrap_or("")
        .trim();

    if content.is_empty() {
        return Err(OllamaError::Other("Ollama returned an empty response.".to_string()));
    }

    Ok(content.to_string())
}
