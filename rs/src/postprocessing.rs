use serde::{Deserialize, Deserializer, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::thread;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Executable {
    #[default]
    None,
    AtomicParsley,
    FFmpeg,
    FFprobe,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Step {
    #[default]
    None,
    Merger,
    ModifyChapters,
    SplitChapters,
    ExtractAudio,
    VideoRemuxer,
    VideoConverter,
    Metadata,
    EmbedSubtitle,
    EmbedThumbnail,
    SubtitlesConverter,
    ThumbnailsConverter,
    FixupStretched,
    FixupM4a,
    FixupM3u8,
    FixupTimestamp,
    FixupDuration,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Argument {
    #[serde(alias = "Args")]
    args: String,
    #[serde(alias = "Executable")]
    executable: Executable,
    #[serde(alias = "Name")]
    name: String,
    #[serde(alias = "Step", alias = "postProcessor", alias = "PostProcessor")]
    step: Step,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(
        rename = "postprocessingArguments",
        alias = "PostprocessingArguments",
        deserialize_with = "deserialize_arguments"
    )]
    arguments: Vec<Argument>,
    #[serde(alias = "CropAudioThumbnails")]
    crop_audio_thumbnails: bool,
    #[serde(alias = "EmbedChapters")]
    embed_chapters: bool,
    #[serde(alias = "EmbedMetadata")]
    embed_metadata: bool,
    #[serde(alias = "EmbedSubtitles")]
    embed_subtitles: bool,
    #[serde(alias = "EmbedThumbnails")]
    embed_thumbnails: bool,
    #[serde(alias = "RemoveSourceData")]
    remove_source_data: bool,
    #[serde(rename = "postprocessingThreads", alias = "PostprocessingThreads")]
    threads: i32,
}

impl Argument {
    pub fn new(
        name: impl Into<String>,
        step: Step,
        executable: Executable,
        args: impl Into<String>,
    ) -> Self {
        Self {
            args: args.into(),
            executable,
            name: name.into(),
            step,
        }
    }

    pub fn args(&self) -> &str {
        &self.args
    }

    pub fn set_args(&mut self, value: impl Into<String>) {
        self.args = value.into();
    }

    pub fn executable(&self) -> Executable {
        self.executable
    }

    pub fn set_executable(&mut self, value: Executable) {
        self.executable = value;
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    pub fn step(&self) -> Step {
        self.step
    }

    pub fn set_step(&mut self, value: Step) {
        self.step = value;
    }

    pub fn to_argument_string(&self) -> String {
        let executable = match self.executable {
            Executable::None => "",
            Executable::AtomicParsley => "AtomicParsley",
            Executable::FFmpeg => "ffmpeg",
            Executable::FFprobe => "ffprobe",
        };
        let step = match self.step {
            Step::None => "",
            Step::Merger => "Merger",
            Step::ModifyChapters => "ModifyChapters",
            Step::SplitChapters => "SplitChapters",
            Step::ExtractAudio => "ExtractAudio",
            Step::VideoRemuxer => "VideoRemuxer",
            Step::VideoConverter => "VideoConverter",
            Step::Metadata => "Metadata",
            Step::EmbedSubtitle => "EmbedSubtitle",
            Step::EmbedThumbnail => "EmbedThumbnail",
            Step::SubtitlesConverter => "SubtitlesConverter",
            Step::ThumbnailsConverter => "ThumbnailsConverter",
            Step::FixupStretched => "FixupStretched",
            Step::FixupM4a => "FixupM4a",
            Step::FixupM3u8 => "FixupM3u8",
            Step::FixupTimestamp => "FixupTimestamp",
            Step::FixupDuration => "FixupDuration",
        };
        match (self.step, self.executable) {
            (Step::None, Executable::None) => self.args.clone(),
            (Step::None, _) => format!("{}:{}", executable, self.args),
            (_, Executable::None) => format!("{}:{}", step, self.args),
            _ => format!("{}+{}:{}", step, executable, self.args),
        }
    }
}

impl Options {
    pub fn arguments(&self) -> &[Argument] {
        &self.arguments
    }

    pub fn set_arguments(&mut self, mut value: Vec<Argument>) {
        value.sort_by(|a, b| a.name.cmp(&b.name));
        self.arguments = value;
    }

    pub fn crop_audio_thumbnails(&self) -> bool {
        self.crop_audio_thumbnails
    }

    pub fn set_crop_audio_thumbnails(&mut self, value: bool) {
        self.crop_audio_thumbnails = value;
    }

    pub fn embed_chapters(&self) -> bool {
        self.embed_chapters
    }

    pub fn set_embed_chapters(&mut self, value: bool) {
        self.embed_chapters = value;
    }

    pub fn embed_metadata(&self) -> bool {
        self.embed_metadata
    }

    pub fn set_embed_metadata(&mut self, value: bool) {
        self.embed_metadata = value;
    }

    pub fn embed_subtitles(&self) -> bool {
        self.embed_subtitles
    }

    pub fn set_embed_subtitles(&mut self, value: bool) {
        self.embed_subtitles = value;
    }

    pub fn embed_thumbnails(&self) -> bool {
        self.embed_thumbnails
    }

    pub fn set_embed_thumbnails(&mut self, value: bool) {
        self.embed_thumbnails = value;
    }

    pub fn remove_source_data(&self) -> bool {
        self.remove_source_data
    }

    pub fn set_remove_source_data(&mut self, value: bool) {
        self.remove_source_data = value;
    }

    pub fn threads(&self) -> i32 {
        self.threads
    }

    pub fn set_threads(&mut self, value: i32) {
        let max = thread::available_parallelism().map_or(1, |threads| threads.get() as i32);
        self.threads = if (1..=max).contains(&value) {
            value
        } else {
            max
        };
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            arguments: Vec::new(),
            crop_audio_thumbnails: false,
            embed_chapters: false,
            embed_metadata: true,
            embed_subtitles: true,
            embed_thumbnails: true,
            remove_source_data: false,
            threads: thread::available_parallelism().map_or(1, |threads| threads.get() as i32),
        }
    }
}

fn deserialize_arguments<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Argument>, D::Error> {
    let mut arguments: Vec<Argument> = Vec::deserialize(deserializer)?;
    arguments.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(arguments)
}
