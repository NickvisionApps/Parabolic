use crate::{audio, human, subtitle, translation, video, ytdlp};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use serde_with::{DurationSeconds, serde_as};
use std::{cmp, fmt, time::Duration};
use strum::VariantArray;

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
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr, VariantArray,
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

#[serde_as]
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeFrame {
    #[serde_as(as = "DurationSeconds<u64>")]
    end: Duration,
    #[serde_as(as = "DurationSeconds<u64>")]
    start: Duration,
}

impl Type {
    pub const fn dot_extension(&self) -> &'static str {
        match *self {
            Self::AudioGeneric | Self::VideoGeneric => "",
            Self::Mp4 => ".mp4",
            Self::Webm => ".webm",
            Self::Mkv => ".mkv",
            Self::Mov => ".mov",
            Self::Avi => ".avi",
            Self::Mp3 => ".mp3",
            Self::M4a => ".m4a",
            Self::Opus => ".opus",
            Self::Flac => ".flac",
            Self::Wav => ".wav",
            Self::Ogg => ".ogg",
        }
    }

    pub const fn is_audio(&self) -> bool {
        matches!(
            self,
            Self::AudioGeneric
                | Self::Mp3
                | Self::M4a
                | Self::Opus
                | Self::Flac
                | Self::Wav
                | Self::Ogg
        )
    }

    pub const fn is_generic(&self) -> bool {
        matches!(self, Self::VideoGeneric | Self::AudioGeneric)
    }

    pub const fn is_video(&self) -> bool {
        matches!(
            self,
            Self::VideoGeneric | Self::Mp4 | Self::Webm | Self::Mkv | Self::Mov | Self::Avi
        )
    }

    pub const fn should_recode(&self) -> bool {
        matches!(self, Self::Webm | Self::Mov | Self::Avi)
    }

    pub fn supports_subtitle(&self, subtitle_type: &subtitle::Type) -> bool {
        match *subtitle_type {
            subtitle::Type::Any | subtitle::Type::Vtt => self.is_video() && *self != Self::Avi,
            subtitle::Type::Srt => self.is_video() && !matches!(self, Self::Webm | Self::Avi),
            subtitle::Type::Ass => *self == Self::Mkv,
            subtitle::Type::Lrc => self.is_audio(),
            subtitle::Type::Srv3 | subtitle::Type::Ttml => false,
        }
    }

    pub const fn supports_thumbnails(&self) -> bool {
        matches!(
            self,
            Self::Mp4
                | Self::Mkv
                | Self::Mov
                | Self::Mp3
                | Self::M4a
                | Self::Opus
                | Self::Flac
                | Self::Ogg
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

    pub fn from_ytdlp(format: &ytdlp::Format) -> Self {
        let id = format.id().unwrap_or_default().to_owned();
        let resolution = format.resolution().unwrap_or_default();
        let (kind, video_resolution) = if resolution == "audio only" {
            (Kind::Audio, None)
        } else if format.note() == Some("storyboard") {
            (Kind::Image, resolution.parse().ok())
        } else {
            (Kind::Video, resolution.parse().ok())
        };
        let acodec = format.acodec().unwrap_or_default().to_lowercase();
        let audio_codec = if acodec.contains("flac") || acodec.contains("alac") {
            Some(audio::Codec::Flac)
        } else if acodec.contains("wav") || acodec.contains("aiff") {
            Some(audio::Codec::Wav)
        } else if acodec.contains("opus") {
            Some(audio::Codec::Opus)
        } else if acodec.contains("mp3")
            || ["mp4a.40.34", "mp4a.69", "mp4a.6b"].contains(&acodec.as_str())
        {
            Some(audio::Codec::Mp3)
        } else if acodec.contains("aac") || acodec.contains("mp4a") {
            Some(audio::Codec::Aac)
        } else {
            None
        };
        let frame_rate = format.fps().and_then(|fps| {
            if fps == 24.0 {
                Some(video::FrameRate::Fps24)
            } else if fps == 30.0 {
                Some(video::FrameRate::Fps30)
            } else if fps == 60.0 {
                Some(video::FrameRate::Fps60)
            } else {
                None
            }
        });
        let vcodec = format.vcodec().unwrap_or_default().to_lowercase();
        let video_codec = if vcodec.contains("vp09") || vcodec.contains("vp9") {
            Some(video::Codec::Vp9)
        } else if vcodec.contains("av01") {
            Some(video::Codec::Av01)
        } else if vcodec.contains("avc1") || vcodec.contains("h264") {
            Some(video::Codec::H264)
        } else if vcodec.contains("hevc")
            || vcodec.contains("h265")
            || vcodec.contains("hvc1")
            || vcodec.contains("hev1")
        {
            Some(video::Codec::H265)
        } else {
            None
        };
        Self {
            audio_codec,
            audio_language: format
                .language()
                .filter(|language| !language.is_empty())
                .map(|language| {
                    audio::Language::new(language, id.to_lowercase().contains("audiodesc"))
                }),
            bitrate: format.tbr(),
            bytes: format.filesize().unwrap_or_default(),
            extension: format.ext().unwrap_or_default().to_owned(),
            frame_rate,
            id,
            kind,
            protocol: format.protocol().unwrap_or_default().to_owned(),
            video_codec,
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

    pub const fn audio_codec(&self) -> Option<audio::Codec> {
        self.audio_codec
    }

    pub const fn audio_language(&self) -> Option<&audio::Language> {
        self.audio_language.as_ref()
    }

    pub const fn bitrate(&self) -> Option<f64> {
        self.bitrate
    }

    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn extension(&self) -> &str {
        &self.extension
    }

    pub const fn frame_rate(&self) -> Option<video::FrameRate> {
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

    pub const fn kind(&self) -> Kind {
        self.kind
    }

    pub fn protocol(&self) -> &str {
        &self.protocol
    }

    pub const fn video_codec(&self) -> Option<video::Codec> {
        self.video_codec
    }

    pub const fn video_resolution(&self) -> Option<&video::Resolution> {
        self.video_resolution.as_ref()
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sections: Vec<String> = match self.kind {
            Kind::Video => vec![
                self.video_resolution.as_ref().map(ToString::to_string),
                self.audio_language.as_ref().map(ToString::to_string),
                self.video_codec
                    .filter(|codec| *codec != video::Codec::Any)
                    .map(|codec| codec.to_string()),
                self.frame_rate
                    .filter(|frame_rate| *frame_rate != video::FrameRate::Any)
                    .map(|frame_rate| frame_rate.to_string()),
                self.audio_codec
                    .filter(|codec| *codec != audio::Codec::Any)
                    .map(|codec| codec.to_string()),
                self.bitrate.map(human::bitrate),
            ],
            Kind::Audio => vec![
                self.bitrate.map(human::bitrate),
                self.audio_language.as_ref().map(ToString::to_string),
                self.audio_codec
                    .filter(|codec| *codec != audio::Codec::Any)
                    .map(|codec| codec.to_string()),
            ],
            Kind::Image => vec![self.video_resolution.as_ref().map(ToString::to_string)],
            Kind::Unknown => Vec::new(),
        }
        .into_iter()
        .flatten()
        .collect();
        if self.bytes > 0 {
            sections.push(human::size(self.bytes));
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
            .map_or_default(|language| language.language().to_lowercase())
            .cmp(
                &other
                    .audio_language
                    .as_ref()
                    .map_or_default(|language| language.language().to_lowercase()),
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

    pub const fn end(&self) -> Duration {
        self.end
    }

    pub const fn start(&self) -> Duration {
        self.start
    }

    pub fn to_argument_string(&self) -> String {
        let start = human::time(self.start);
        let duration = human::time(self.end - self.start);
        format!("-ss {start} -t {duration}")
    }
}

impl fmt::Display for TimeFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", human::time(self.start), human::time(self.end))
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
