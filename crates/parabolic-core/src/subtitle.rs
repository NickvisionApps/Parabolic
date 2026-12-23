use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Type {
    #[default]
    Any,
    Vtt,
    Srt,
    Ass,
    Lrc,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Language {
    is_auto_generated: bool,
    language: String,
}

impl Language {
    pub fn new(language: impl Into<String>, is_auto_generated: bool) -> Self {
        Self {
            is_auto_generated,
            language: language.into(),
        }
    }

    pub fn is_auto_generated(&self) -> bool {
        self.is_auto_generated
    }

    pub fn set_is_auto_generated(&mut self, value: bool) {
        self.is_auto_generated = value;
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_language(&mut self, value: impl Into<String>) {
        self.language = value.into();
    }

    pub fn to_translated_string(&self, translator: &translation::Translator) -> String {
        if self.is_auto_generated {
            format!("{} ({})", self.language, translator._g("Auto-generated"))
        } else {
            self.language.clone()
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_auto_generated {
            write!(f, "{} (Auto-generated)", self.language)
        } else {
            write!(f, "{}", self.language)
        }
    }
}

impl Ord for Language {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        self.is_auto_generated
            .cmp(&other.is_auto_generated)
            .then_with(|| self.language.cmp(&other.language))
    }
}

impl PartialOrd for Language {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}
