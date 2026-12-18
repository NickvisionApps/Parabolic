use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Video,
    Audio,
    Image,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Type {
    VideoGeneric,
    Mp4,
    Webm,
    Mkv,
    Mov,
    Avi,
    AudioGeneric,
    Mp3,
    M4a,
    Opus,
    Flac,
    Wav,
    Ogg,
}
