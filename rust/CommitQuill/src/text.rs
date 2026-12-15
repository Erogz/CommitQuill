use crate::llm::{LlmError, Provider};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Tr,
    De,
    Es,
    Fr,
}

impl Lang {
    pub fn from_setting(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "tr" => Lang::Tr,
            "de" => Lang::De,
            "es" => Lang::Es,
            "fr" => Lang::Fr,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Fr => "fr",
        }
    }
}

pub fn pick(lang: Lang, en: &'static str, tr: &'static str) -> &'static str {
    match lang {
        Lang::Tr => tr,
        Lang::En => en,
        other => crate::i18n::lookup(other.code(), en).unwrap_or(en),
    }
}

pub fn llm(lang: Lang, error: &LlmError) -> String {
    if !matches!(lang, Lang::En | Lang::Tr) {
        return llm_other(lang, error);
    }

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
        LlmError::ForeignServer(_provider, port) => {
            if english {
                format!("Port {port} is used by another local process. Close it and try again.")
            } else {
                format!("{port} portunu başka bir yerel süreç kullanıyor. Kapatıp yeniden dene.")
            }
        }
    }
}

pub fn rule(lang: Lang, message: &str) -> String {
    if !matches!(lang, Lang::En | Lang::Tr) {
        return rule_other(lang, message);
    }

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
    if message == "the diff changes code, so 'docs' is not the right type" {
        return if english {
            "The diff changes code, so 'docs' is not the right type."
        } else {
            "Diff kod değiştiriyor, bu yüzden 'docs' doğru tür değil."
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
    if !matches!(lang, Lang::En | Lang::Tr) {
        return git_other(lang, message);
    }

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

fn llm_other(lang: Lang, error: &LlmError) -> String {
    let unavailable = |en: &'static str| pick(lang, en, "").to_string();

    match error {
        LlmError::Unavailable(provider) => match provider {
            Provider::Ollama => unavailable("Ollama is not running. Start it with: ollama serve"),
            Provider::LmStudio => {
                unavailable("LM Studio is not running. Start the local server in LM Studio.")
            }
            Provider::Jan => unavailable("Jan is not running. Start the local API server in Jan."),
            Provider::KoboldCpp => {
                unavailable("KoboldCpp is not running. Open KoboldCpp with a model loaded.")
            }
            Provider::LlamaCpp => {
                unavailable("llama.cpp is not running. Start llama-server with a model loaded.")
            }
        },
        LlmError::ModelMissing(provider, model) => match lang {
            Lang::Es => match provider {
                Provider::Ollama => {
                    format!("El modelo '{model}' no está instalado. Ejecuta: ollama pull {model}")
                }
                _ => format!(
                    "El modelo '{model}' no está instalado en {}. Cárgalo allí.",
                    provider.label()
                ),
            },
            Lang::Fr => match provider {
                Provider::Ollama => {
                    format!("Le modèle '{model}' n'est pas installé. Exécutez : ollama pull {model}")
                }
                _ => format!(
                    "Le modèle '{model}' n'est pas installé dans {}. Chargez-le là-bas.",
                    provider.label()
                ),
            },
            _ => match provider {
                Provider::Ollama => {
                    format!("Modell '{model}' ist nicht installiert. Führe aus: ollama pull {model}")
                }
                _ => format!(
                    "Modell '{model}' ist in {} nicht installiert. Lade es dort.",
                    provider.label()
                ),
            },
        },
        LlmError::Timeout(provider) => match lang {
            Lang::Es => format!("{} no respondió a tiempo.", provider.label()),
            Lang::Fr => format!("{} n'a pas répondu à temps.", provider.label()),
            _ => format!("{} hat nicht rechtzeitig geantwortet.", provider.label()),
        },
        LlmError::Rejected(provider, message) => match lang {
            Lang::Es => format!("{} rechazó la solicitud. {message}", provider.label()),
            Lang::Fr => format!("{} a refusé la requête. {message}", provider.label()),
            _ => format!("{} hat die Anfrage abgelehnt. {message}", provider.label()),
        },
        LlmError::NeedsKey(provider) => match lang {
            Lang::Es => format!(
                "{} requiere una clave API. Desactiva la contraseña del servidor.",
                provider.label()
            ),
            Lang::Fr => format!(
                "{} exige une clé API. Désactivez le mot de passe du serveur.",
                provider.label()
            ),
            _ => format!(
                "{} verlangt einen API-Schlüssel. Schalte das Serverpasswort ab.",
                provider.label()
            ),
        },
        LlmError::Empty(provider) => match lang {
            Lang::Es => format!("{} devolvió un mensaje vacío.", provider.label()),
            Lang::Fr => format!("{} a renvoyé un message vide.", provider.label()),
            _ => format!("{} hat eine leere Nachricht zurückgegeben.", provider.label()),
        },
        LlmError::BadResponse(provider, message) => match lang {
            Lang::Es => format!("{} devolvió una respuesta inesperada: {message}", provider.label()),
            Lang::Fr => format!("{} a renvoyé une réponse inattendue : {message}", provider.label()),
            _ => format!("{} hat unerwartet geantwortet: {message}", provider.label()),
        },
        LlmError::ForeignServer(_provider, port) => match lang {
            Lang::Es => format!(
                "El puerto {port} lo usa otro proceso local. Ciérralo e inténtalo de nuevo."
            ),
            Lang::Fr => format!(
                "Le port {port} est utilisé par un autre processus local. Fermez-le et réessayez."
            ),
            _ => format!(
                "Port {port} wird von einem anderen lokalen Prozess verwendet. Schließe ihn und versuche es erneut."
            ),
        },
    }
}

fn rule_other(lang: Lang, message: &str) -> String {
    let static_message = match message {
        "empty response" => Some("The model returned an empty message."),
        "the first line is not a valid Conventional Commit subject" => {
            Some("The first line is not a valid Conventional Commit subject.")
        }
        "the description is empty" => Some("The description is empty."),
        "the scope is not closed" => Some("The scope is not closed."),
        "the diff changes code, so 'docs' is not the right type" => {
            Some("The diff changes code, so 'docs' is not the right type.")
        }
        "the subject is longer than 50 characters" => Some("The subject is longer than 50 characters."),
        "the response contains code fences" => Some("The message contains code fences."),
        _ => None,
    };

    if let Some(key) = static_message {
        return pick(lang, key, "").to_string();
    }

    if let Some(kind) = message
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix("' is not a Conventional Commits type"))
    {
        return match lang {
            Lang::Es => format!("'{kind}' no es un tipo válido de Conventional Commits."),
            Lang::Fr => format!("'{kind}' n'est pas un type Conventional Commits valide."),
            _ => format!("'{kind}' ist kein gültiger Conventional-Commits-Typ."),
        };
    }
    if let Some(line) = message.strip_prefix("a body line is longer than 72 characters: ") {
        return match lang {
            Lang::Es => format!("Una línea del cuerpo supera los 72 caracteres: {line}"),
            Lang::Fr => format!("Une ligne du corps dépasse 72 caractères : {line}"),
            _ => format!("Eine Textzeile ist länger als 72 Zeichen: {line}"),
        };
    }

    message.to_string()
}

fn git_other(lang: Lang, message: &str) -> String {
    if let Some(detail) = message.strip_prefix("Could not run git: ") {
        return match lang {
            Lang::Es => format!("No se pudo ejecutar git: {detail}"),
            Lang::Fr => format!("Impossible d'exécuter git : {detail}"),
            _ => format!("git konnte nicht ausgeführt werden: {detail}"),
        };
    }
    if message == "Not a folder." {
        return match lang {
            Lang::Es => "Esto no es una carpeta.".to_string(),
            Lang::Fr => "Ce n'est pas un dossier.".to_string(),
            _ => "Das ist kein Ordner.".to_string(),
        };
    }

    message.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_all_languages() {
        assert_eq!(pick(Lang::En, "Ready", "Hazır"), "Ready");
        assert_eq!(pick(Lang::Tr, "Ready", "Hazır"), "Hazır");
        assert_eq!(pick(Lang::De, "Ready", "Hazır"), "Bereit");
        assert_eq!(pick(Lang::De, "Not a known key", "x"), "Not a known key");
        assert_eq!(Lang::from_setting("TR"), Lang::Tr);
        assert_eq!(Lang::from_setting("de"), Lang::De);
        assert_eq!(Lang::from_setting("en"), Lang::En);
        assert_eq!(Lang::from_setting("auto"), Lang::En);
    }

    #[test]
    fn localizes_rule_errors_in_german() {
        assert_eq!(
            rule(Lang::De, "empty response"),
            "Das Modell hat eine leere Nachricht zurückgegeben."
        );
        assert!(rule(Lang::De, "'foo' is not a Conventional Commits type").contains("foo"));
        assert!(rule(Lang::De, "a body line is longer than 72 characters: abc").contains("abc"));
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
