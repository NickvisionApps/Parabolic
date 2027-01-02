use crate::{config, translation};
use parabolic_macros::{Configure, HumanError};
use serde::{Deserialize, Deserializer, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{fmt, thread};
use strum::VariantArray;

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "ARG")]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("the arguments of the argument cannot be empty")]
    #[human(code = 1, description = translation::_g("Enter the arguments."), expected)]
    EmptyArgs,
    #[error("the name of the argument cannot be empty")]
    #[human(code = 2, description = translation::_g("Enter a name for the argument."), expected)]
    EmptyName,
    #[error("an argument with that name already exists")]
    #[human(code = 3, description = translation::_g("An argument with that name already exists."), expected)]
    NameTaken,
    #[error("an argument with that name does not exist")]
    #[human(code = 4, description = translation::_g("An argument with that name does not exist."))]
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
    step: Step,
}

#[derive(Debug, Serialize, Deserialize, Configure)]
#[serde(default, rename_all = "camelCase")]
#[configure(key = "postprocessing_options")]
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

impl fmt::Display for Executable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::None => f.write_str(&translation::_g("None")),
            Self::AtomicParsley => f.write_str("AtomicParsley"),
            Self::FFmpeg => f.write_str("FFmpeg"),
            Self::FFprobe => f.write_str("FFprobe"),
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::None => f.write_str(&translation::_g("None")),
            Self::Merger => f.write_str("Merger"),
            Self::ModifyChapters => f.write_str("ModifyChapters"),
            Self::SplitChapters => f.write_str("SplitChapters"),
            Self::ExtractAudio => f.write_str("ExtractAudio"),
            Self::VideoRemuxer => f.write_str("VideoRemuxer"),
            Self::VideoConverter => f.write_str("VideoConverter"),
            Self::Metadata => f.write_str("Metadata"),
            Self::EmbedSubtitle => f.write_str("EmbedSubtitle"),
            Self::EmbedThumbnail => f.write_str("EmbedThumbnail"),
            Self::SubtitlesConverter => f.write_str("SubtitlesConverter"),
            Self::ThumbnailsConverter => f.write_str("ThumbnailsConverter"),
            Self::FixupStretched => f.write_str("FixupStretched"),
            Self::FixupM4a => f.write_str("FixupM4a"),
            Self::FixupM3u8 => f.write_str("FixupM3u8"),
            Self::FixupTimestamp => f.write_str("FixupTimestamp"),
            Self::FixupDuration => f.write_str("FixupDuration"),
        }
    }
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

    pub const fn executable(&self) -> Executable {
        self.executable
    }

    pub const fn set_executable(&mut self, value: Executable) {
        self.executable = value;
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    pub const fn step(&self) -> Step {
        self.step
    }

    pub const fn set_step(&mut self, value: Step) {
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
        let mut argument = String::from(step);
        if !step.is_empty() && !executable.is_empty() {
            argument.push('+');
        }
        argument.push_str(executable);
        if !argument.is_empty() {
            argument.push(':');
        }
        argument.push_str(&self.args);
        argument
    }
}

impl Options {
    pub fn max_threads() -> i32 {
        thread::available_parallelism().map_or(1, |threads| {
            i32::try_from(threads.get()).unwrap_or(i32::MAX)
        })
    }

    pub fn add_argument(&mut self, argument: Argument) -> Result<(), Error> {
        self.validate_argument(&argument, None)?;
        self.arguments.push(argument);
        self.arguments.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(())
    }

    pub fn arguments(&self) -> &[Argument] {
        &self.arguments
    }

    pub const fn crop_audio_thumbnails(&self) -> bool {
        self.crop_audio_thumbnails
    }

    pub const fn set_crop_audio_thumbnails(&mut self, value: bool) {
        self.crop_audio_thumbnails = value;
    }

    pub const fn embed_chapters(&self) -> bool {
        self.embed_chapters
    }

    pub const fn set_embed_chapters(&mut self, value: bool) {
        self.embed_chapters = value;
    }

    pub const fn embed_metadata(&self) -> bool {
        self.embed_metadata
    }

    pub const fn set_embed_metadata(&mut self, value: bool) {
        self.embed_metadata = value;
    }

    pub const fn embed_subtitles(&self) -> bool {
        self.embed_subtitles
    }

    pub const fn set_embed_subtitles(&mut self, value: bool) {
        self.embed_subtitles = value;
    }

    pub const fn embed_thumbnails(&self) -> bool {
        self.embed_thumbnails
    }

    pub const fn set_embed_thumbnails(&mut self, value: bool) {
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

    pub const fn remove_source_data(&self) -> bool {
        self.remove_source_data
    }

    pub const fn set_remove_source_data(&mut self, value: bool) {
        self.remove_source_data = value;
    }

    pub const fn threads(&self) -> i32 {
        self.threads
    }

    pub fn set_threads(&mut self, value: i32) {
        self.threads = if (1..=Self::max_threads()).contains(&value) {
            value
        } else {
            Self::max_threads()
        };
    }

    pub fn update_argument(&mut self, name: &str, argument: Argument) -> Result<(), Error> {
        let index = self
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
            threads: Self::max_threads(),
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
