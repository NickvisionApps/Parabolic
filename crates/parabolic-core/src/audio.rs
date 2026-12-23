use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fmt;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Codec {
    #[default]
    Any,
    Flac,
    Wav,
    Opus,
    Aac,
    Mp4a,
    Mp3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Language {
    audio_description: bool,
    language: String,
}

impl fmt::Display for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Codec::Any => "Any",
            Codec::Flac => "FLAC",
            Codec::Wav => "WAV",
            Codec::Opus => "OPUS",
            Codec::Aac => "AAC",
            Codec::Mp4a => "MP4A",
            Codec::Mp3 => "MP3",
        })
    }
}

impl Language {
    pub fn new(language: impl Into<String>, audio_description: bool) -> Self {
        Self {
            audio_description,
            language: language.into(),
        }
    }

    pub fn has_audio_description(&self) -> bool {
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
