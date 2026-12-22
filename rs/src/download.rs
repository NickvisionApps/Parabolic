use crate::{file, subtitle, video};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct Manager {
    options: Options,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(alias = "MaxNumberOfActiveDownloads")]
    max_number_of_active_downloads: i32,
    #[serde(alias = "OverwriteExistingFiles")]
    overwrite_existing_files: bool,
    #[serde(alias = "PreventSuspend")]
    prevent_suspend: bool,
    #[serde(rename = "ytdlpDownloadArgs", alias = "YtdlpDownloadArgs")]
    ytdlp_arguments: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PreviousDownloadOptions {
    #[serde(alias = "AudioBitrate")]
    audio_bitrate: f64,
    #[serde(alias = "AudioFormatIds", deserialize_with = "deserialize_format_ids")]
    audio_format_ids: HashMap<file::Type, String>,
    #[serde(alias = "AudioOnlyFileType")]
    audio_only_file_type: file::Type,
    #[serde(alias = "DownloadImmediatelyAsAudio")]
    download_immediately_as_audio: bool,
    #[serde(alias = "DownloadImmediatelyAsVideo")]
    download_immediately_as_video: bool,
    #[serde(alias = "ExportDescription")]
    export_description: bool,
    #[serde(rename = "exportM3U", alias = "ExportM3U")]
    export_m3u: bool,
    #[serde(alias = "FullFileType")]
    full_file_type: file::Type,
    #[serde(alias = "NumberTitles")]
    number_titles: bool,
    #[serde(alias = "PostprocessingArgumentNames")]
    postprocessing_argument_names: Vec<String>,
    #[serde(alias = "ReverseDownloadOrder")]
    reverse_download_order: bool,
    #[serde(alias = "SaveFolder")]
    save_folder: PathBuf,
    #[serde(alias = "SplitChapters")]
    split_chapters: bool,
    #[serde(alias = "SubtitleLanguages")]
    subtitle_languages: Vec<subtitle::Language>,
    #[serde(alias = "VideoFormatIds", deserialize_with = "deserialize_format_ids")]
    video_format_ids: HashMap<file::Type, String>,
    #[serde(alias = "VideoOnlyFileType")]
    video_only_file_type: file::Type,
    #[serde(alias = "VideoResolution")]
    video_resolution: video::Resolution,
}

impl Manager {
    pub fn set_options(&mut self, options: Options) {
        self.options = options;
    }
}

impl Options {
    pub fn max_number_of_active_downloads(&self) -> i32 {
        self.max_number_of_active_downloads
    }

    pub fn set_max_number_of_active_downloads(&mut self, value: i32) {
        self.max_number_of_active_downloads = if !(1..=10).contains(&value) { 5 } else { value };
    }

    pub fn overwrite_existing_files(&self) -> bool {
        self.overwrite_existing_files
    }

    pub fn set_overwrite_existing_files(&mut self, value: bool) {
        self.overwrite_existing_files = value;
    }

    pub fn prevent_suspend(&self) -> bool {
        self.prevent_suspend
    }

    pub fn set_prevent_suspend(&mut self, value: bool) {
        self.prevent_suspend = value;
    }

    pub fn ytdlp_arguments(&self) -> &str {
        &self.ytdlp_arguments
    }

    pub fn set_ytdlp_arguments(&mut self, value: impl Into<String>) {
        self.ytdlp_arguments = value.into();
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            max_number_of_active_downloads: 5,
            overwrite_existing_files: true,
            prevent_suspend: false,
            ytdlp_arguments: String::new(),
        }
    }
}

impl PreviousDownloadOptions {
    pub fn audio_bitrate(&self) -> f64 {
        self.audio_bitrate
    }

    pub fn set_audio_bitrate(&mut self, value: f64) {
        self.audio_bitrate = value;
    }

    pub fn audio_format_ids(&self) -> &HashMap<file::Type, String> {
        &self.audio_format_ids
    }

    pub fn set_audio_format_ids(&mut self, value: HashMap<file::Type, String>) {
        self.audio_format_ids = value;
    }

    pub fn audio_only_file_type(&self) -> &file::Type {
        &self.audio_only_file_type
    }

    pub fn set_audio_only_file_type(&mut self, value: file::Type) {
        self.audio_only_file_type = value;
    }

    pub fn download_immediately_as_audio(&self) -> bool {
        self.download_immediately_as_audio
    }

    pub fn set_download_immediately_as_audio(&mut self, value: bool) {
        self.download_immediately_as_audio = value;
    }

    pub fn download_immediately_as_video(&self) -> bool {
        self.download_immediately_as_video
    }

    pub fn set_download_immediately_as_video(&mut self, value: bool) {
        self.download_immediately_as_video = value;
    }

    pub fn export_description(&self) -> bool {
        self.export_description
    }

    pub fn set_export_description(&mut self, value: bool) {
        self.export_description = value;
    }

    pub fn export_m3u(&self) -> bool {
        self.export_m3u
    }

    pub fn set_export_m3u(&mut self, value: bool) {
        self.export_m3u = value;
    }

    pub fn full_file_type(&self) -> &file::Type {
        &self.full_file_type
    }

    pub fn set_full_file_type(&mut self, value: file::Type) {
        self.full_file_type = value;
    }

    pub fn number_titles(&self) -> bool {
        self.number_titles
    }

    pub fn set_number_titles(&mut self, value: bool) {
        self.number_titles = value;
    }

    pub fn postprocessing_argument_names(&self) -> &[String] {
        &self.postprocessing_argument_names
    }

    pub fn set_postprocessing_argument_names(&mut self, value: Vec<String>) {
        self.postprocessing_argument_names = value;
    }

    pub fn reverse_download_order(&self) -> bool {
        self.reverse_download_order
    }

    pub fn set_reverse_download_order(&mut self, value: bool) {
        self.reverse_download_order = value;
    }

    pub fn save_folder(&self) -> PathBuf {
        if self.save_folder.exists() {
            self.save_folder.clone()
        } else {
            dirs::download_dir().unwrap_or_default()
        }
    }

    pub fn set_save_folder(&mut self, value: impl Into<PathBuf>) {
        self.save_folder = value.into();
    }

    pub fn split_chapters(&self) -> bool {
        self.split_chapters
    }

    pub fn set_split_chapters(&mut self, value: bool) {
        self.split_chapters = value;
    }

    pub fn subtitle_languages(&self) -> &[subtitle::Language] {
        &self.subtitle_languages
    }

    pub fn set_subtitle_languages(&mut self, value: Vec<subtitle::Language>) {
        self.subtitle_languages = value;
    }

    pub fn video_format_ids(&self) -> &HashMap<file::Type, String> {
        &self.video_format_ids
    }

    pub fn set_video_format_ids(&mut self, value: HashMap<file::Type, String>) {
        self.video_format_ids = value;
    }

    pub fn video_only_file_type(&self) -> &file::Type {
        &self.video_only_file_type
    }

    pub fn set_video_only_file_type(&mut self, value: file::Type) {
        self.video_only_file_type = value;
    }

    pub fn video_resolution(&self) -> &video::Resolution {
        &self.video_resolution
    }

    pub fn set_video_resolution(&mut self, value: video::Resolution) {
        self.video_resolution = value;
    }
}

impl Default for PreviousDownloadOptions {
    fn default() -> Self {
        Self {
            audio_bitrate: f64::MAX,
            audio_format_ids: [
                file::Type::VideoGeneric,
                file::Type::Mp4,
                file::Type::Mkv,
                file::Type::Webm,
                file::Type::Mov,
                file::Type::Avi,
                file::Type::AudioGeneric,
                file::Type::Mp3,
                file::Type::M4a,
                file::Type::Opus,
                file::Type::Flac,
                file::Type::Wav,
                file::Type::Ogg,
            ]
            .into_iter()
            .map(|file_type| (file_type, "BEST_AUDIO".to_string()))
            .collect(),
            audio_only_file_type: file::Type::Mp3,
            download_immediately_as_audio: false,
            download_immediately_as_video: false,
            export_description: false,
            export_m3u: false,
            full_file_type: file::Type::Mp4,
            number_titles: false,
            postprocessing_argument_names: Vec::new(),
            reverse_download_order: false,
            save_folder: dirs::download_dir().unwrap_or_default(),
            split_chapters: false,
            subtitle_languages: Vec::new(),
            video_format_ids: [
                file::Type::VideoGeneric,
                file::Type::Mp4,
                file::Type::Mkv,
                file::Type::Webm,
                file::Type::Mov,
                file::Type::Avi,
            ]
            .into_iter()
            .map(|file_type| (file_type, "BEST_VIDEO".to_string()))
            .chain(
                [
                    file::Type::AudioGeneric,
                    file::Type::Mp3,
                    file::Type::M4a,
                    file::Type::Opus,
                    file::Type::Flac,
                    file::Type::Wav,
                    file::Type::Ogg,
                ]
                .into_iter()
                .map(|file_type| (file_type, "NONE_VIDEO".to_string())),
            )
            .collect(),
            video_only_file_type: file::Type::Mp4,
            video_resolution: video::Resolution::default(),
        }
    }
}

fn deserialize_format_ids<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<file::Type, String>, D::Error> {
    HashMap::<String, String>::deserialize(deserializer)?
        .into_iter()
        .map(|(key, value)| {
            serde_json::from_str::<file::Type>(&key)
                .map(|file_type| (file_type, value))
                .map_err(serde::de::Error::custom)
        })
        .collect()
}
