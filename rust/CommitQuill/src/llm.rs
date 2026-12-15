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
    ForeignServer(Provider, u16),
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
            Self::ForeignServer(provider, port) => write!(
                f,
                "{} port {port} is owned by another local process. Close it and try again.",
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Listener {
    Absent,
    Ours,
    Foreign,
}

// The request carries the diff. A fixed loopback port can be claimed by any
// local user before the real server starts, so only talk to our own process.
fn ensure_local(provider: Provider, base: &str) -> Result<(), LlmError> {
    let port = base
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.split('/').next())
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(0);
    match listener_owner(port) {
        Listener::Foreign => Err(LlmError::ForeignServer(provider, port)),
        Listener::Absent | Listener::Ours => Ok(()),
    }
}

#[cfg(unix)]
fn own_uid() -> Option<u32> {
    if cfg!(target_os = "linux") {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|line| line.starts_with("Uid:"))?;
        let mut fields = line.split_whitespace().skip(1);
        fields.next()?;
        return fields.next()?.parse().ok();
    }
    None
}

#[cfg(target_os = "linux")]
fn listener_owner(port: u16) -> Listener {
    let Some(own) = own_uid() else {
        return Listener::Foreign;
    };
    let Some(inode) = listener_inode(port) else {
        return Listener::Absent;
    };
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Listener::Foreign;
    };
    let needle = format!("socket:[{inode}]");
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().parse::<u32>().is_err() {
            continue;
        }
        let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            let Ok(target) = std::fs::read_link(fd.path()) else {
                continue;
            };
            if target.to_string_lossy() == needle {
                let status = std::fs::read_to_string(entry.path().join("status")).unwrap_or_default();
                let uid = status
                    .lines()
                    .find(|line| line.starts_with("Uid:"))
                    .and_then(|line| line.split_whitespace().nth(2))
                    .and_then(|value| value.parse::<u32>().ok());
                return match uid {
                    Some(uid) if uid == own => Listener::Ours,
                    _ => Listener::Foreign,
                };
            }
        }
    }
    Listener::Foreign
}

#[cfg(target_os = "linux")]
fn listener_inode(port: u16) -> Option<String> {
    for (path, v6) in [("/proc/net/tcp", false), ("/proc/net/tcp6", true)] {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 10 || fields[3] != "0A" {
                continue;
            }
            let Some((address, local_port)) = fields[1].split_once(':') else {
                continue;
            };
            if u16::from_str_radix(local_port, 16) != Ok(port) {
                continue;
            }
            let loopback = if v6 {
                matches!(
                    address,
                    "00000000000000000000000001000000" | "00000000000000000000000000000000"
                )
            } else {
                matches!(address, "0100007F" | "00000000")
            };
            if loopback {
                return Some(fields[9].to_string());
            }
        }
    }
    None
}

#[cfg(windows)]
fn listener_owner(port: u16) -> Listener {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Security::EqualSid;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcess};

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    let pid = match listener_pid(port) {
        Ok(Some(pid)) => pid,
        Ok(None) => return Listener::Absent,
        Err(()) => return Listener::Foreign,
    };
    if pid == std::process::id() {
        return Listener::Ours;
    }

    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return Listener::Foreign;
        }
        let ours = (|| {
            let (current_buffer, current_sid) = process_sid(GetCurrentProcess())?;
            let (other_buffer, other_sid) = process_sid(process)?;
            let same = EqualSid(current_sid, other_sid) != 0;
            drop(current_buffer);
            drop(other_buffer);
            Some(same)
        })();
        CloseHandle(process);
        match ours {
            Some(true) => Listener::Ours,
            _ => Listener::Foreign,
        }
    }
}

#[cfg(windows)]
unsafe fn process_sid(
    process: windows_sys::Win32::Foundation::HANDLE,
) -> Option<(Vec<usize>, windows_sys::Win32::Security::PSID)> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Security::{GetTokenInformation, PSID, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows_sys::Win32::System::Threading::OpenProcessToken;

    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut needed: u32 = 0;
        let _ = GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            CloseHandle(token);
            return None;
        }
        let words = (needed as usize).div_ceil(std::mem::size_of::<usize>());
        let mut buffer: Vec<usize> = vec![0; words];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            needed,
            &mut needed,
        );
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let user = buffer.as_ptr().cast::<TOKEN_USER>();
        let sid: PSID = (*user).User.Sid;
        Some((buffer, sid))
    }
}

#[cfg(windows)]
fn listener_pid(port: u16) -> Result<Option<u32>, ()> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6TABLE_OWNER_PID, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
        MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    };
    const AF_INET: u32 = 2;
    const AF_INET6: u32 = 23;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

    unsafe {
        for family in [AF_INET, AF_INET6] {
            let mut size: u32 = 0;
            let first = GetExtendedTcpTable(
                std::ptr::null_mut(),
                &mut size,
                0,
                family,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if first != ERROR_INSUFFICIENT_BUFFER && first != 0 {
                return Err(());
            }
            if size == 0 {
                continue;
            }
            let words = (size as usize).div_ceil(std::mem::size_of::<usize>());
            let mut buffer: Vec<usize> = vec![0; words];
            let mut filled = size;
            let code = GetExtendedTcpTable(
                buffer.as_mut_ptr().cast(),
                &mut filled,
                0,
                family,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if code != 0 {
                return Err(());
            }
            if family == AF_INET {
                let table = buffer.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
                let count = (*table).dwNumEntries as usize;
                let rows = std::ptr::addr_of!((*table).table).cast::<MIB_TCPROW_OWNER_PID>();
                for index in 0..count {
                    let row = &*rows.add(index);
                    if u16::from_be(row.dwLocalPort as u16) != port {
                        continue;
                    }
                    let loopback = row.dwLocalAddr == 0
                        || row.dwLocalAddr == u32::from_ne_bytes([127, 0, 0, 1]);
                    if loopback {
                        return Ok(Some(row.dwOwningPid));
                    }
                }
            } else {
                let table = buffer.as_ptr().cast::<MIB_TCP6TABLE_OWNER_PID>();
                let count = (*table).dwNumEntries as usize;
                let rows = std::ptr::addr_of!((*table).table).cast::<MIB_TCP6ROW_OWNER_PID>();
                for index in 0..count {
                    let row = &*rows.add(index);
                    if u16::from_be(row.dwLocalPort as u16) != port {
                        continue;
                    }
                    let mut loopback_addr = [0u8; 16];
                    loopback_addr[15] = 1;
                    let wildcard = [0u8; 16];
                    if row.ucLocalAddr == loopback_addr || row.ucLocalAddr == wildcard {
                        return Ok(Some(row.dwOwningPid));
                    }
                }
            }
        }
    }
    Ok(None)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn listener_owner(_port: u16) -> Listener {
    Listener::Ours
}

pub fn models(provider: Provider) -> Result<Vec<String>, LlmError> {
    match provider.openai_base() {
        Some(base) => {
            ensure_local(provider, base)?;
            openai_models_at(provider, base)
        }
        None => {
            ensure_local(provider, "http://127.0.0.1:11434")?;
            ollama_models()
        }
    }
}

pub fn complete(
    provider: Provider,
    model: &str,
    system: &str,
    user: &str,
) -> Result<String, LlmError> {
    match provider.openai_base() {
        Some(base) => {
            ensure_local(provider, base)?;
            openai_complete_at(provider, base, model, system, user)
        }
        None => {
            ensure_local(provider, "http://127.0.0.1:11434")?;
            ollama_complete(model, system, user)
        }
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
    fn allows_its_own_listener_and_an_absent_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let base = format!("http://{address}/v1");

        assert!(ensure_local(Provider::Jan, &base).is_ok());
        drop(listener);
        assert!(ensure_local(Provider::Jan, &base).is_ok());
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
