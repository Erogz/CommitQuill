use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CommitStyle {
    #[default]
    #[serde(rename = "50/72")]
    FiftySeventy,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(rename = "LastRepo")]
    pub last_repo: Option<String>,
    #[serde(rename = "Model")]
    pub model: String,
    #[serde(rename = "Language")]
    pub language: String,
    #[serde(rename = "CommitStyle")]
    pub commit_style: CommitStyle,
    #[serde(rename = "UiLanguage")]
    pub ui_language: String,
    #[serde(rename = "Provider")]
    pub provider: String,
    #[serde(rename = "CheckUpdates")]
    pub check_updates: bool,
    #[serde(rename = "Emoji")]
    pub emoji: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_repo: None,
            model: "qwen2.5-coder:7b".to_string(),
            language: "auto".to_string(),
            commit_style: CommitStyle::FiftySeventy,
            ui_language: "en".to_string(),
            provider: "auto".to_string(),
            check_updates: true,
            emoji: true,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };

        fs::read_to_string(path)
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else {
            return;
        };

        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    fn path() -> Option<PathBuf> {
        dirs::data_dir().map(|dir| dir.join("CommitQuill").join("settings.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_existing_settings_format() {
        let json = r#"{"LastRepo":"C:\\repo","Model":"qwen2.5-coder:7b","Language":"en"}"#;
        let settings: Settings = serde_json::from_str(json).expect("settings");
        assert_eq!(settings.last_repo.as_deref(), Some(r"C:\repo"));
        assert_eq!(settings.language, "en");
    }

    #[test]
    fn uses_defaults_for_missing_fields() {
        let settings: Settings = serde_json::from_str("{}").expect("settings");
        assert_eq!(settings.model, "qwen2.5-coder:7b");
        assert_eq!(settings.language, "auto");
        assert_eq!(settings.provider, "auto");
        assert_eq!(settings.commit_style, CommitStyle::FiftySeventy);
        assert!(settings.check_updates);
        assert!(settings.emoji);
    }

    #[test]
    fn reads_the_emoji_preference() {
        let settings: Settings = serde_json::from_str(r#"{"Emoji":false}"#).expect("settings");
        assert!(!settings.emoji);
    }

    #[test]
    fn reads_the_update_preference() {
        let settings: Settings = serde_json::from_str(r#"{"CheckUpdates":false}"#).expect("settings");
        assert!(!settings.check_updates);
    }

    #[test]
    fn reads_both_commit_styles() {
        let standard: Settings =
            serde_json::from_str(r#"{"CommitStyle":"50/72"}"#).expect("standard style");
        let detailed: Settings =
            serde_json::from_str(r#"{"CommitStyle":"detailed"}"#).expect("detailed style");

        assert_eq!(standard.commit_style, CommitStyle::FiftySeventy);
        assert_eq!(detailed.commit_style, CommitStyle::Detailed);
    }
}
