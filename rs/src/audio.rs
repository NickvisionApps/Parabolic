use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    language: String,
    audio_description: bool,
}

impl Language {
    pub fn new(language: impl Into<String>, audio_description: bool) -> Self {
        Self {
            language: language.into(),
            audio_description,
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn has_audio_description(&self) -> bool {
        self.audio_description
    }
}
