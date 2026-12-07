use crate::llm::{LlmError, Provider};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    pub fn from_setting(value: &str) -> Self {
        if value.eq_ignore_ascii_case("tr") {
            Lang::Tr
        } else {
            Lang::En
        }
    }
}

pub fn pick(lang: Lang, en: &'static str, tr: &'static str) -> &'static str {
    match lang {
        Lang::Tr => tr,
        Lang::En => en,
    }
}

pub fn llm(lang: Lang, error: &LlmError) -> String {
    let english = matches!(lang, Lang::En);

    match error {
        LlmError::Unavailable(provider) => match (provider, english) {
            (Provider::Ollama, true) => {
                "Ollama is not running. Start it with: ollama serve".to_string()
            }
            (Provider::Ollama, false) => {
                "Ollama çalışmıyor. Şununla başlat: ollama serve".to_string()
            }
            (Provider::LmStudio, true) => {
                "LM Studio is not running. Start the local server in LM Studio.".to_string()
            }
            (Provider::LmStudio, false) => {
                "LM Studio çalışmıyor. LM Studio'da yerel sunucuyu başlat.".to_string()
            }
            (Provider::Jan, true) => {
                "Jan is not running. Start the local API server in Jan.".to_string()
            }
            (Provider::Jan, false) => {
                "Jan çalışmıyor. Jan'da yerel API sunucusunu başlat.".to_string()
            }
            (Provider::KoboldCpp, true) => {
                "KoboldCpp is not running. Open KoboldCpp with a model loaded.".to_string()
            }
            (Provider::KoboldCpp, false) => {
                "KoboldCpp çalışmıyor. KoboldCpp'i model yüklü olarak aç.".to_string()
            }
            (Provider::LlamaCpp, true) => {
                "llama.cpp is not running. Start llama-server with a model loaded.".to_string()
            }
            (Provider::LlamaCpp, false) => {
                "llama.cpp çalışmıyor. llama-server'ı model yüklü olarak başlat.".to_string()
            }
        },
        LlmError::ModelMissing(provider, model) => match (provider, english) {
            (Provider::Ollama, true) => {
                format!("Model '{model}' is not installed. Run: ollama pull {model}")
            }
            (Provider::Ollama, false) => {
                format!("Model '{model}' kurulu değil. Şunu çalıştır: ollama pull {model}")
            }
            (_, true) => format!(
                "Model '{model}' is not installed in {}. Load it there.",
                provider.label()
            ),
            (_, false) => format!(
                "Model '{model}' {} içinde kurulu değil. Orada yükle.",
                provider.label()
            ),
        },
        LlmError::Timeout(provider) => {
            if english {
                format!("{} did not respond in time.", provider.label())
            } else {
                format!("{} zamanında yanıt vermedi.", provider.label())
            }
        }
        LlmError::Rejected(provider, message) => {
            if english {
                format!("{} rejected the request. {message}", provider.label())
            } else {
                format!("{} isteği reddetti. {message}", provider.label())
            }
        }
        LlmError::NeedsKey(provider) => {
            if english {
                format!(
                    "{} requires an API key. Turn off the server password.",
                    provider.label()
                )
            } else {
                format!(
                    "{} API anahtarı istiyor. Sunucu parolasını kapat.",
                    provider.label()
                )
            }
        }
        LlmError::Empty(provider) => {
            if english {
                format!("{} returned an empty message.", provider.label())
            } else {
                format!("{} boş bir mesaj döndürdü.", provider.label())
            }
        }
        LlmError::BadResponse(provider, message) => {
            if english {
                format!("{} returned an unexpected response: {message}", provider.label())
            } else {
                format!("{} beklenmeyen bir yanıt döndürdü: {message}", provider.label())
            }
        }
    }
}

pub fn rule(lang: Lang, message: &str) -> String {
    let english = matches!(lang, Lang::En);

    if message == "empty response" {
        return if english {
            "The model returned an empty message."
        } else {
            "Model boş bir mesaj döndürdü."
        }
        .to_string();
    }
    if message == "the first line is not a valid Conventional Commit subject" {
        return if english {
            "The first line is not a valid Conventional Commit subject."
        } else {
            "İlk satır geçerli bir Conventional Commits başlığı değil."
        }
        .to_string();
    }
    if message == "the description is empty" {
        return if english {
            "The description is empty."
        } else {
            "Açıklama boş."
        }
        .to_string();
    }
    if message == "the scope is not closed" {
        return if english {
            "The scope is not closed."
        } else {
            "Kapsam parantezi kapatılmamış."
        }
        .to_string();
    }
    if message == "the subject is longer than 50 characters" {
        return if english {
            "The subject is longer than 50 characters."
        } else {
            "Konu satırı 50 karakterden uzun."
        }
        .to_string();
    }
    if message == "the response contains code fences" {
        return if english {
            "The message contains code fences."
        } else {
            "Mesaj kod bloğu içeriyor."
        }
        .to_string();
    }
    if let Some(kind) = message
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix("' is not a Conventional Commits type"))
    {
        return if english {
            format!("'{kind}' is not a Conventional Commits type.")
        } else {
            format!("'{kind}' geçerli bir Conventional Commits türü değil.")
        };
    }
    if let Some(line) = message.strip_prefix("a body line is longer than 72 characters: ") {
        return if english {
            format!("A body line is longer than 72 characters: {line}")
        } else {
            format!("Bir gövde satırı 72 karakterden uzun: {line}")
        };
    }

    message.to_string()
}

pub fn git(lang: Lang, message: &str) -> String {
    let english = matches!(lang, Lang::En);

    if let Some(detail) = message.strip_prefix("Could not run git: ") {
        return if english {
            format!("Could not run git: {detail}")
        } else {
            format!("Git çalıştırılamadı: {detail}")
        };
    }
    if message == "Not a folder." {
        return if english {
            "This is not a folder."
        } else {
            "Bu bir klasör değil."
        }
        .to_string();
    }

    message.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_both_languages() {
        assert_eq!(pick(Lang::En, "Ready", "Hazır"), "Ready");
        assert_eq!(pick(Lang::Tr, "Ready", "Hazır"), "Hazır");
        assert_eq!(Lang::from_setting("TR"), Lang::Tr);
        assert_eq!(Lang::from_setting("en"), Lang::En);
        assert_eq!(Lang::from_setting("auto"), Lang::En);
    }

    #[test]
    fn localizes_llm_errors() {
        let error = LlmError::Unavailable(Provider::Ollama);
        assert!(llm(Lang::En, &error).starts_with("Ollama is not running."));
        assert!(llm(Lang::Tr, &error).starts_with("Ollama çalışmıyor."));

        let error = LlmError::ModelMissing(Provider::Ollama, "qwen2.5-coder:7b".into());
        assert!(llm(Lang::Tr, &error).contains("ollama pull qwen2.5-coder:7b"));
        assert!(llm(Lang::En, &error).contains("is not installed"));
    }

    #[test]
    fn localizes_rule_errors() {
        assert_eq!(
            rule(Lang::En, "empty response"),
            "The model returned an empty message."
        );
        assert_eq!(
            rule(Lang::Tr, "empty response"),
            "Model boş bir mesaj döndürdü."
        );
        assert!(rule(Lang::Tr, "'foo' is not a Conventional Commits type").contains("foo"));
        assert!(rule(Lang::En, "a body line is longer than 72 characters: abc").starts_with("A body"));
    }

    #[test]
    fn localizes_git_errors() {
        assert_eq!(
            git(Lang::En, "Could not run git: denied"),
            "Could not run git: denied"
        );
        assert_eq!(
            git(Lang::Tr, "Could not run git: denied"),
            "Git çalıştırılamadı: denied"
        );
    }
}
