use std::time::Duration;

use serde_json::Value;
use ureq::tls::{TlsConfig, TlsProvider};

const LATEST_RELEASE: &str = "https://api.github.com/repos/Erogz/CommitQuill/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/Erogz/CommitQuill/releases";

pub struct Update {
    pub version: String,
    pub url: String,
}

pub fn check(current: &str) -> Option<Update> {
    check_at(LATEST_RELEASE, current)
}

fn check_at(url: &str, current: &str) -> Option<Update> {
    let mut response = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .build(),
            )
            .timeout_global(Some(Duration::from_secs(4)))
            .build(),
    )
    .get(url)
    .header("User-Agent", "CommitQuill")
    .header("Accept", "application/vnd.github+json")
    .call()
    .ok()?;

    let body: Value = response.body_mut().read_json().ok()?;
    let tag = body["tag_name"].as_str()?.trim();
    if tag.contains('-') {
        return None;
    }

    let version = tag.trim_start_matches('v');
    if !is_newer(version, current) {
        return None;
    }

    let url = body["html_url"]
        .as_str()
        .filter(|url| url.starts_with("https://github.com/Erogz/CommitQuill/"))
        .unwrap_or(RELEASES_PAGE)
        .to_string();

    Some(Update {
        version: version.to_string(),
        url,
    })
}

fn is_newer(latest: &str, current: &str) -> bool {
    parse_version(latest) > parse_version(current)
}

fn parse_version(version: &str) -> (u32, u32, u32) {
    let mut parts = version.split('.').map(|part| {
        part.chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse::<u32>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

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
        format!("http://{address}/latest")
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("1.9.0", "1.8.0"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.8.0", "1.8.0"));
        assert!(!is_newer("1.7.9", "1.8.0"));
    }

    #[test]
    fn reads_the_latest_release() {
        let url = serve_once(
            r#"{"tag_name":"v1.9.0","html_url":"https://github.com/Erogz/CommitQuill/releases/tag/v1.9.0"}"#,
        );

        let update = check_at(&url, "1.8.0").expect("update");

        assert_eq!(update.version, "1.9.0");
        assert!(update.url.ends_with("v1.9.0"));
    }

    #[test]
    fn ignores_a_release_url_outside_the_repository() {
        let url = serve_once(r#"{"tag_name":"v1.9.0","html_url":"http://example.com/update.exe"}"#);

        let update = check_at(&url, "1.8.0").expect("update");

        assert!(update.version == "1.9.0");
        assert!(update.url == RELEASES_PAGE);
    }

    #[test]
    fn ignores_prereleases_and_older_tags() {
        let url = serve_once(r#"{"tag_name":"v1.9.0-beta","html_url":"https://example.com"}"#);
        assert!(check_at(&url, "1.8.0").is_none());

        let url = serve_once(r#"{"tag_name":"v1.8.0","html_url":"https://example.com"}"#);
        assert!(check_at(&url, "1.8.0").is_none());
    }
}
