use crate::{audio, subtitle, translation, video};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt, time::Duration};

pub const BEST_AUDIO_ID: &str = "BEST_AUDIO";
pub const BEST_VIDEO_ID: &str = "BEST_VIDEO";
pub const NONE_AUDIO_ID: &str = "NONE_AUDIO";
pub const NONE_VIDEO_ID: &str = "NONE_VIDEO";
pub const WORST_AUDIO_ID: &str = "WORST_AUDIO";
pub const WORST_VIDEO_ID: &str = "WORST_VIDEO";

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize_repr, Deserialize_repr,
)]
#[repr(u8)]
pub enum Kind {
    Video,
    Audio,
    Image,
    #[default]
    Unknown,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize_repr, Deserialize_repr,
)]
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Format {
    audio_codec: Option<audio::Codec>,
    audio_language: Option<audio::Language>,
    bitrate: Option<f64>,
    bytes: u64,
    extension: String,
    frame_rate: Option<video::FrameRate>,
    id: String,
    kind: Kind,
    protocol: String,
    video_codec: Option<video::Codec>,
    video_resolution: Option<video::Resolution>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeFrame {
    #[serde(
        deserialize_with = "deserialize_seconds",
        serialize_with = "serialize_seconds"
    )]
    end: Duration,
    #[serde(
        deserialize_with = "deserialize_seconds",
        serialize_with = "serialize_seconds"
    )]
    start: Duration,
}

impl Type {
    pub fn dot_extension(&self) -> &'static str {
        match self {
            Type::VideoGeneric => "",
            Type::Mp4 => ".mp4",
            Type::Webm => ".webm",
            Type::Mkv => ".mkv",
            Type::Mov => ".mov",
            Type::Avi => ".avi",
            Type::AudioGeneric => "",
            Type::Mp3 => ".mp3",
            Type::M4a => ".m4a",
            Type::Opus => ".opus",
            Type::Flac => ".flac",
            Type::Wav => ".wav",
            Type::Ogg => ".ogg",
        }
    }

    pub fn is_audio(&self) -> bool {
        matches!(
            self,
            Type::AudioGeneric
                | Type::Mp3
                | Type::M4a
                | Type::Opus
                | Type::Flac
                | Type::Wav
                | Type::Ogg
        )
    }

    pub fn is_generic(&self) -> bool {
        matches!(self, Type::VideoGeneric | Type::AudioGeneric)
    }

    pub fn is_video(&self) -> bool {
        matches!(
            self,
            Type::VideoGeneric | Type::Mp4 | Type::Webm | Type::Mkv | Type::Mov | Type::Avi
        )
    }

    pub fn should_recode(&self) -> bool {
        matches!(self, Type::Webm | Type::Mov | Type::Avi)
    }

    pub fn supports_subtitle(&self, subtitle_type: &subtitle::Type) -> bool {
        match subtitle_type {
            subtitle::Type::Any | subtitle::Type::Vtt => self.is_video() && *self != Type::Avi,
            subtitle::Type::Srt => self.is_video() && !matches!(self, Type::Webm | Type::Avi),
            subtitle::Type::Ass => self.is_video() && *self != Type::Mkv,
            subtitle::Type::Lrc => self.is_audio(),
        }
    }

    pub fn supports_thumbnails(&self) -> bool {
        matches!(
            self,
            Type::Mp4
                | Type::Mkv
                | Type::Mov
                | Type::Mp3
                | Type::M4a
                | Type::Opus
                | Type::Flac
                | Type::Ogg
        )
    }
}

impl Format {
    pub fn new(id: impl Into<String>, protocol: impl Into<String>, kind: Kind) -> Self {
        Self {
            id: id.into(),
            kind,
            protocol: protocol.into(),
            ..Self::default()
        }
    }

    pub fn from_ytdlp_json(json: &Value) -> Self {
        let id = json["format_id"].as_str().unwrap_or_default().to_owned();
        let resolution = json["resolution"].as_str().unwrap_or_default();
        let (kind, video_resolution) = if resolution == "audio only" {
            (Kind::Audio, None)
        } else if json["format_note"].as_str() == Some("storyboard") {
            (Kind::Image, resolution.parse().ok())
        } else {
            (Kind::Video, resolution.parse().ok())
        };
        let acodec = json["acodec"]
            .as_str()
            .map(str::to_lowercase)
            .unwrap_or_default();
        let vcodec = json["vcodec"]
            .as_str()
            .map(str::to_lowercase)
            .unwrap_or_default();
        Self {
            audio_codec: if acodec.contains("flac") || acodec.contains("alac") {
                Some(audio::Codec::Flac)
            } else if acodec.contains("wav") || acodec.contains("aiff") {
                Some(audio::Codec::Wav)
            } else if acodec.contains("opus") {
                Some(audio::Codec::Opus)
            } else if acodec.contains("aac") {
                Some(audio::Codec::Aac)
            } else if acodec.contains("mp4a") {
                Some(audio::Codec::Mp4a)
            } else if acodec.contains("mp3") {
                Some(audio::Codec::Mp3)
            } else {
                None
            },
            audio_language: json["language"]
                .as_str()
                .filter(|language| !language.is_empty())
                .map(|language| {
                    audio::Language::new(language, id.to_lowercase().contains("audiodesc"))
                }),
            bitrate: json["tbr"].as_f64(),
            bytes: json["filesize"].as_u64().unwrap_or_default(),
            extension: json["ext"].as_str().unwrap_or_default().to_owned(),
            frame_rate: json["fps"].as_f64().and_then(|fps| {
                if fps == 24.0 {
                    Some(video::FrameRate::Fps24)
                } else if fps == 30.0 {
                    Some(video::FrameRate::Fps30)
                } else if fps == 60.0 {
                    Some(video::FrameRate::Fps60)
                } else {
                    None
                }
            }),
            id,
            kind,
            protocol: json["protocol"].as_str().unwrap_or_default().to_owned(),
            video_codec: if vcodec.contains("vp09") || vcodec.contains("vp9") {
                Some(video::Codec::Vp9)
            } else if vcodec.contains("av01") {
                Some(video::Codec::Av01)
            } else if vcodec.contains("avc1") || vcodec.contains("h264") {
                Some(video::Codec::H264)
            } else if vcodec.contains("hevc") || vcodec.contains("h265") {
                Some(video::Codec::H265)
            } else {
                None
            },
            video_resolution,
        }
    }

    pub fn best_audio() -> Self {
        Self::new(BEST_AUDIO_ID, "BEST", Kind::Audio)
    }

    pub fn best_video() -> Self {
        Self::new(BEST_VIDEO_ID, "BEST", Kind::Video)
    }

    pub fn none_audio() -> Self {
        Self::new(NONE_AUDIO_ID, "NONE", Kind::Audio)
    }

    pub fn none_video() -> Self {
        Self::new(NONE_VIDEO_ID, "NONE", Kind::Video)
    }

    pub fn worst_audio() -> Self {
        Self::new(WORST_AUDIO_ID, "WORST", Kind::Audio)
    }

    pub fn worst_video() -> Self {
        Self::new(WORST_VIDEO_ID, "WORST", Kind::Video)
    }

    pub fn audio_codec(&self) -> Option<audio::Codec> {
        self.audio_codec
    }

    pub fn audio_language(&self) -> Option<&audio::Language> {
        self.audio_language.as_ref()
    }

    pub fn bitrate(&self) -> Option<f64> {
        self.bitrate
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn extension(&self) -> &str {
        &self.extension
    }

    pub fn frame_rate(&self) -> Option<video::FrameRate> {
        self.frame_rate
    }

    pub fn has_preferred_audio_codec(&self, preferred: audio::Codec) -> bool {
        preferred == audio::Codec::Any || self.audio_codec.is_none_or(|codec| codec == preferred)
    }

    pub fn has_preferred_frame_rate(&self, preferred: video::FrameRate) -> bool {
        preferred == video::FrameRate::Any
            || self
                .frame_rate
                .is_none_or(|frame_rate| frame_rate == preferred)
    }

    pub fn has_preferred_video_codec(&self, preferred: video::Codec) -> bool {
        preferred == video::Codec::Any || self.video_codec.is_none_or(|codec| codec == preferred)
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn protocol(&self) -> &str {
        &self.protocol
    }

    pub fn video_codec(&self) -> Option<video::Codec> {
        self.video_codec
    }

    pub fn video_resolution(&self) -> Option<&video::Resolution> {
        self.video_resolution.as_ref()
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sections: Vec<String> = match self.kind {
            Kind::Video => vec![
                self.video_resolution
                    .as_ref()
                    .map(|resolution| resolution.to_string()),
                self.audio_language
                    .as_ref()
                    .map(|language| language.to_string()),
                self.video_codec
                    .filter(|codec| *codec != video::Codec::Any)
                    .map(|codec| codec.to_string()),
                self.frame_rate
                    .filter(|frame_rate| *frame_rate != video::FrameRate::Any)
                    .map(|frame_rate| frame_rate.to_string()),
                self.audio_codec
                    .filter(|codec| *codec != audio::Codec::Any)
                    .map(|codec| codec.to_string()),
                self.bitrate.map(|bitrate| format!("{bitrate}k")),
            ],
            Kind::Audio => vec![
                self.bitrate.map(|bitrate| format!("{bitrate}k")),
                self.audio_language
                    .as_ref()
                    .map(|language| language.to_string()),
                self.audio_codec
                    .filter(|codec| *codec != audio::Codec::Any)
                    .map(|codec| codec.to_string()),
            ],
            Kind::Image => vec![
                self.video_resolution
                    .as_ref()
                    .map(|resolution| resolution.to_string()),
            ],
            Kind::Unknown => Vec::new(),
        }
        .into_iter()
        .flatten()
        .collect();
        if self.bytes > 0 {
            let bytes = self.bytes as f64;
            sections.push(if bytes > 1024.0 * 1024.0 * 1024.0 {
                translation::_f("{:.2f} GiB", &[&(bytes / (1024.0 * 1024.0 * 1024.0))])
            } else if bytes > 1024.0 * 1024.0 {
                translation::_f("{:.2f} MiB", &[&(bytes / (1024.0 * 1024.0))])
            } else if bytes > 1024.0 {
                translation::_f("{:.2f} KiB", &[&(bytes / 1024.0)])
            } else {
                translation::_f("{:.2f} B", &[&bytes])
            });
        }
        let id = match self.id.as_str() {
            BEST_VIDEO_ID | BEST_AUDIO_ID => translation::_g("Best"),
            WORST_VIDEO_ID | WORST_AUDIO_ID => translation::_g("Worst"),
            NONE_VIDEO_ID | NONE_AUDIO_ID => translation::_g("None"),
            _ => self.id.clone(),
        };
        if sections.is_empty() {
            f.write_str(&id)
        } else {
            write!(f, "{} ({})", sections.join(" | "), id)
        }
    }
}

impl Eq for Format {}

impl Ord for Format {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let bitrate = self
            .bitrate
            .partial_cmp(&other.bitrate)
            .unwrap_or(cmp::Ordering::Equal);
        let language = self
            .audio_language
            .as_ref()
            .map(|language| language.language().to_lowercase())
            .unwrap_or_default()
            .cmp(
                &other
                    .audio_language
                    .as_ref()
                    .map(|language| language.language().to_lowercase())
                    .unwrap_or_default(),
            );
        self.video_resolution
            .cmp(&other.video_resolution)
            .then_with(|| self.kind.cmp(&other.kind))
            .then_with(|| {
                if self.kind == Kind::Video {
                    language.then(bitrate)
                } else {
                    bitrate.then(language)
                }
            })
            .then_with(|| self.id.cmp(&other.id))
    }
}

impl PartialEq for Format {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for Format {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl TimeFrame {
    pub fn new(start: Duration, end: Duration) -> Self {
        let start = Duration::from_secs(start.as_secs());
        Self {
            end: Duration::from_secs(end.as_secs()).max(start),
            start,
        }
    }

    pub fn end(&self) -> Duration {
        self.end
    }

    pub fn start(&self) -> Duration {
        self.start
    }
}

impl fmt::Display for TimeFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}:{:02} - {:02}:{:02}:{:02}",
            self.start.as_secs() / 3600,
            self.start.as_secs() / 60 % 60,
            self.start.as_secs() % 60,
            self.end.as_secs() / 3600,
            self.end.as_secs() / 60 % 60,
            self.end.as_secs() % 60
        )
    }
}

impl Ord for TimeFrame {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        self.start.cmp(&other.start).then(self.end.cmp(&other.end))
    }
}

impl PartialOrd for TimeFrame {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn deserialize_seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
    u64::deserialize(deserializer).map(Duration::from_secs)
}

fn serialize_seconds<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(duration.as_secs())
}
