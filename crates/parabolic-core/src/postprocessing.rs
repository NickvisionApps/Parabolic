use crate::{
    config::{self, Configure},
    translation,
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{fmt, thread};
use strum::VariantArray;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("the arguments of the argument cannot be empty")]
    EmptyArgs,
    #[error("the name of the argument cannot be empty")]
    EmptyName,
    #[error("an argument with that name already exists")]
    NameTaken,
    #[error("an argument with that name does not exist")]
    NotFound,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray,
)]
#[repr(u8)]
pub enum Executable {
    #[default]
    None,
    AtomicParsley,
    FFmpeg,
    FFprobe,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray,
)]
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

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Argument {
    args: String,
    executable: Executable,
    name: String,
    #[serde(alias = "postProcessor")]
    step: Step,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(deserialize_with = "deserialize_arguments")]
    arguments: Vec<Argument>,
    crop_audio_thumbnails: bool,
    embed_chapters: bool,
    embed_metadata: bool,
    embed_subtitles: bool,
    embed_thumbnails: bool,
    remove_source_data: bool,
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

impl fmt::Display for Executable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Executable::None => f.write_str(&translation::_g("None")),
            Executable::AtomicParsley => f.write_str("AtomicParsley"),
            Executable::FFmpeg => f.write_str("FFmpeg"),
            Executable::FFprobe => f.write_str("FFprobe"),
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Step::None => f.write_str(&translation::_g("None")),
            Step::Merger => f.write_str("Merger"),
            Step::ModifyChapters => f.write_str("ModifyChapters"),
            Step::SplitChapters => f.write_str("SplitChapters"),
            Step::ExtractAudio => f.write_str("ExtractAudio"),
            Step::VideoRemuxer => f.write_str("VideoRemuxer"),
            Step::VideoConverter => f.write_str("VideoConverter"),
            Step::Metadata => f.write_str("Metadata"),
            Step::EmbedSubtitle => f.write_str("EmbedSubtitle"),
            Step::EmbedThumbnail => f.write_str("EmbedThumbnail"),
            Step::SubtitlesConverter => f.write_str("SubtitlesConverter"),
            Step::ThumbnailsConverter => f.write_str("ThumbnailsConverter"),
            Step::FixupStretched => f.write_str("FixupStretched"),
            Step::FixupM4a => f.write_str("FixupM4a"),
            Step::FixupM3u8 => f.write_str("FixupM3u8"),
            Step::FixupTimestamp => f.write_str("FixupTimestamp"),
            Step::FixupDuration => f.write_str("FixupDuration"),
        }
    }
}

impl Options {
    pub fn add_argument(&mut self, argument: Argument) -> Result<(), Error> {
        self.validate_argument(&argument, None)?;
        self.arguments.push(argument);
        self.arguments.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(())
    }

    pub fn arguments(&self) -> &[Argument] {
        &self.arguments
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

    pub fn remove_argument(&mut self, name: &str) -> Result<(), Error> {
        let index = self
            .arguments
            .iter()
            .position(|a| a.name() == name)
            .ok_or(Error::NotFound)?;
        self.arguments.remove(index);
        Ok(())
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

    pub fn update_argument(&mut self, name: &str, argument: Argument) -> Result<(), Error> {
        let index: usize = self
            .arguments
            .iter()
            .position(|a| a.name() == name)
            .ok_or(Error::NotFound)?;
        self.validate_argument(&argument, Some(name))?;
        self.arguments[index] = argument;
        self.arguments.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(())
    }

    fn validate_argument(
        &self,
        argument: &Argument,
        previous_name: Option<&str>,
    ) -> Result<(), Error> {
        if argument.name().trim().is_empty() {
            return Err(Error::EmptyName);
        }
        if previous_name != Some(argument.name())
            && self.arguments.iter().any(|a| a.name() == argument.name())
        {
            return Err(Error::NameTaken);
        }
        if argument.args().trim().is_empty() {
            return Err(Error::EmptyArgs);
        }
        Ok(())
    }
}

impl Configure for Options {
    const KEY: &str = "postprocessing_options";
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
    arguments.sort_by(|a, b| a.name().cmp(b.name()));
    Ok(arguments)
}
