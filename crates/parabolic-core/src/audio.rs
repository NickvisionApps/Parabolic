use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fmt;
use strum::VariantArray;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray)]
#[repr(u8)]
pub enum Codec {
    Any,
    Flac,
    Wav,
    Opus,
    Aac,
    Mp3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Language {
    audio_description: bool,
    language: String,
}

impl fmt::Display for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Any => f.write_str(&translation::_g("Any")),
            Self::Flac => f.write_str("FLAC"),
            Self::Wav => f.write_str("WAV"),
            Self::Opus => f.write_str("OPUS"),
            Self::Aac => f.write_str("AAC"),
            Self::Mp3 => f.write_str("MP3"),
        }
    }
}

impl Language {
    pub fn new(language: impl Into<String>, audio_description: bool) -> Self {
        Self {
            audio_description,
            language: language.into(),
        }
    }

    pub const fn has_audio_description(&self) -> bool {
        self.audio_description
    }

    pub fn language(&self) -> &str {
        &self.language
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.audio_description {
            write!(
                f,
                "{} ({})",
                self.language,
                translation::_g("Audio Description")
            )
        } else {
            f.write_str(&self.language)
        }
    }
}
