use crate::{file, keyring, postprocessing, subtitle, video};
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const MAX_DOT_EXTENSION_LENGTH: usize = 15;
const MAX_FILENAME_BYTES: usize = 200;
const MAX_PATH_LENGTH: usize = if cfg!(windows) { 259 } else { 4095 };

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Entry {
    audio_bitrate: Option<f64>,
    audio_format: Option<file::Format>,
    credential: Option<keyring::Credential>,
    export_description: bool,
    file_type: file::Type,
    playlist_position: Option<u64>,
    postprocessing_argument: Option<postprocessing::Argument>,
    requires_playlist_items: bool,
    save_filename: String,
    save_folder: PathBuf,
    split_chapters: bool,
    subtitle_languages: Vec<subtitle::Language>,
    time_frame: Option<file::TimeFrame>,
    url: String,
    video_format: Option<file::Format>,
    video_resolution: Option<video::Resolution>,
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    downloaded_bytes: Option<f64>,
    eta: Option<f64>,
    speed: Option<f64>,
    status: Option<String>,
    total_bytes: Option<f64>,
    total_bytes_estimate: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    Completed(bool),
    #[default]
    Queued,
    Running,
    Stopped,
}

impl Entry {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    pub fn audio_bitrate(&self) -> Option<f64> {
        self.audio_bitrate
    }

    pub fn set_audio_bitrate(&mut self, value: Option<f64>) {
        self.audio_bitrate = value;
    }

    pub fn audio_format(&self) -> Option<&file::Format> {
        self.audio_format.as_ref()
    }

    pub fn set_audio_format(&mut self, value: Option<file::Format>) {
        self.audio_format = value;
    }

    pub fn credential(&self) -> Option<&keyring::Credential> {
        self.credential.as_ref()
    }

    pub fn set_credential(&mut self, value: Option<keyring::Credential>) {
        self.credential = value;
    }

    fn ensure_path_size(&mut self) {
        if self.save_folder.as_os_str().is_empty() || self.save_filename.is_empty() {
            return;
        }
        let excess = (self
            .save_folder
            .join(&self.save_filename)
            .to_string_lossy()
            .chars()
            .count()
            + MAX_DOT_EXTENSION_LENGTH)
            .saturating_sub(MAX_PATH_LENGTH);
        if excess == 0 {
            return;
        }
        let length = self.save_filename.chars().count();
        if length > excess {
            self.save_filename = self.save_filename.chars().take(length - excess).collect();
        } else if self.save_folder.to_string_lossy().chars().count() > excess {
            self.save_folder = dirs::download_dir().unwrap_or_default();
        }
    }

    pub fn export_description(&self) -> bool {
        self.export_description
    }

    pub fn set_export_description(&mut self, value: bool) {
        self.export_description = value;
    }

    pub fn file_type(&self) -> file::Type {
        self.file_type
    }

    pub fn set_file_type(&mut self, value: file::Type) {
        self.file_type = value;
    }

    pub fn path(&self) -> PathBuf {
        self.save_folder.join(format!(
            "{}{}",
            self.save_filename,
            self.file_type.dot_extension()
        ))
    }

    pub fn playlist_position(&self) -> Option<u64> {
        self.playlist_position
    }

    pub fn set_playlist_position(&mut self, value: Option<u64>) {
        self.playlist_position = value;
    }

    pub fn postprocessing_argument(&self) -> Option<&postprocessing::Argument> {
        self.postprocessing_argument.as_ref()
    }

    pub fn set_postprocessing_argument(&mut self, value: Option<postprocessing::Argument>) {
        self.postprocessing_argument = value;
    }

    pub fn requires_playlist_items(&self) -> bool {
        self.requires_playlist_items
    }

    pub fn set_requires_playlist_items(&mut self, value: bool) {
        self.requires_playlist_items = value;
    }

    pub fn save_filename(&self) -> &str {
        &self.save_filename
    }

    pub fn set_save_filename(&mut self, value: impl Into<String>) {
        self.save_filename = value.into();
        self.save_filename
            .truncate(self.save_filename.floor_char_boundary(MAX_FILENAME_BYTES));
        self.ensure_path_size();
    }

    pub fn save_folder(&self) -> &Path {
        &self.save_folder
    }

    pub fn set_save_folder(&mut self, value: impl Into<PathBuf>) {
        self.save_folder = value.into();
        self.ensure_path_size();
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

    pub fn time_frame(&self) -> Option<&file::TimeFrame> {
        self.time_frame.as_ref()
    }

    pub fn set_time_frame(&mut self, value: Option<file::TimeFrame>) {
        self.time_frame = value;
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn set_url(&mut self, value: impl Into<String>) {
        self.url = value.into();
    }

    pub fn video_format(&self) -> Option<&file::Format> {
        self.video_format.as_ref()
    }

    pub fn set_video_format(&mut self, value: Option<file::Format>) {
        self.video_format = value;
    }

    pub fn video_resolution(&self) -> Option<&video::Resolution> {
        self.video_resolution.as_ref()
    }

    pub fn set_video_resolution(&mut self, value: Option<video::Resolution>) {
        self.video_resolution = value;
    }
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            audio_bitrate: None,
            audio_format: None,
            credential: None,
            export_description: false,
            file_type: file::Type::Mp4,
            playlist_position: None,
            postprocessing_argument: None,
            requires_playlist_items: false,
            save_filename: String::new(),
            save_folder: PathBuf::new(),
            split_chapters: false,
            subtitle_languages: Vec::new(),
            time_frame: None,
            url: String::new(),
            video_format: None,
            video_resolution: None,
        }
    }
}

impl Options {
    pub fn max_number_of_active_downloads(&self) -> i32 {
        self.max_number_of_active_downloads
    }

    pub fn set_max_number_of_active_downloads(&mut self, value: i32) {
        self.max_number_of_active_downloads = if (1..=10).contains(&value) { value } else { 5 };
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

    pub fn audio_only_file_type(&self) -> file::Type {
        self.audio_only_file_type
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

    pub fn full_file_type(&self) -> file::Type {
        self.full_file_type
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

    pub fn video_only_file_type(&self) -> file::Type {
        self.video_only_file_type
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
            serde_json::from_str(&key)
                .map(|file_type| (file_type, value))
                .map_err(serde::de::Error::custom)
        })
        .collect()
}
