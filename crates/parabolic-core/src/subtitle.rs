use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt};
use strum::VariantArray;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray)]
#[repr(u8)]
pub enum Type {
    Any,
    Vtt,
    Srt,
    Ass,
    Lrc,
    Srv3,
    Ttml,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Language {
    is_auto_generated: bool,
    language: String,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Any => f.write_str(&translation::_g("Any")),
            Self::Vtt => f.write_str("VTT"),
            Self::Srt => f.write_str("SRT"),
            Self::Ass => f.write_str("ASS"),
            Self::Lrc => f.write_str("LRC"),
            Self::Srv3 => f.write_str("SRV3"),
            Self::Ttml => f.write_str("TTML"),
        }
    }
}

impl Language {
    pub fn new(language: impl Into<String>, is_auto_generated: bool) -> Self {
        Self {
            is_auto_generated,
            language: language.into(),
        }
    }

    pub const fn is_auto_generated(&self) -> bool {
        self.is_auto_generated
    }

    pub const fn set_is_auto_generated(&mut self, value: bool) {
        self.is_auto_generated = value;
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_language(&mut self, value: impl Into<String>) {
        self.language = value.into();
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_auto_generated {
            write!(
                f,
                "{} ({})",
                self.language,
                translation::_g("Auto-generated")
            )
        } else {
            f.write_str(&self.language)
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
