use serde::{Deserialize, Serialize};

const FOLLOW_SYSTEM_LANGUAGE: String = "C".to_string();

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(rename = "translationLanguage", alias = "TranslationLanguage")]
    language: String,
}

impl Options {
    pub fn new(language: impl Into<String>) -> Self {
        let language = language.into();
        Self {
            language: if !language.is_empty() {
                language
            } else {
                FOLLOW_SYSTEM_LANGUAGE
            },
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_language(&mut self, value: impl Into<String>) {
        let value = value.into();
        self.language = if !value.is_empty() {
            value
        } else {
            FOLLOW_SYSTEM_LANGUAGE
        };
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            language: FOLLOW_SYSTEM_LANGUAGE,
        }
    }
}
