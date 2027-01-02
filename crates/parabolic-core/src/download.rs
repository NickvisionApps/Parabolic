use crate::{
    aria2, audio,
    config::{self, Configure},
    cookies, discovery, ffmpeg, file, human, keyring, network, postprocessing, process, subtitle,
    translation, video, ytdlp,
};
use num_traits::ToPrimitive;
use parabolic_macros::{Configure, HumanError};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    fs, io,
    ops::RangeInclusive,
    path::{Path, PathBuf},
    sync::atomic::{AtomicI32, Ordering},
    thread,
    time::Duration,
};
use strum::VariantArray;
use url::Url;

pub const MAX_ACTIVE_DOWNLOADS_RANGE: RangeInclusive<i32> = 1..=10;
pub const SPEED_LIMIT_RANGE: RangeInclusive<i32> = 512..=10240;

pub type ProgressCallback = dyn Fn(&Progress) + Sync;

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "DL")]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("{0}")]
    #[human(code = 1, description = translation::_g("yt-dlp could not download the media."))]
    Failed(String),
    #[error("the file already exists and overwriting is disabled")]
    #[human(code = 2, description = translation::_g("A file with this name already exists and replacing files is turned off."), expected)]
    FileExists,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Process(#[from] process::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Completed(bool),
    Queued,
    Running,
    Stopped,
}

#[derive(Debug, Serialize, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize, Configure)]
#[serde(default, rename_all = "camelCase")]
#[configure(key = "download_options")]
pub struct Options {
    max_number_of_active_downloads: i32,
    overwrite_existing_files: bool,
    prevent_suspend: bool,
    speed_limit: Option<i32>,
    translate_metadata_and_chapters: bool,
    use_part_files: bool,
    use_sponsorblock: bool,
    ytdlp_arguments: String,
}

#[derive(Debug, Serialize, Deserialize, Configure)]
#[serde(default, rename_all = "camelCase")]
#[configure(key = "previous_download_options")]
pub struct PreviousOptions {
    audio_bitrate: f64,
    audio_format_ids: HashMap<file::Type, String>,
    audio_only_file_type: file::Type,
    download_immediately_as_audio: bool,
    download_immediately_as_video: bool,
    export_description: bool,
    export_m3u: bool,
    full_file_type: file::Type,
    number_titles: bool,
    postprocessing_argument_names: Vec<String>,
    reverse_download_order: bool,
    save_folder: PathBuf,
    split_chapters: bool,
    subtitle_languages: Vec<subtitle::Language>,
    video_format_ids: HashMap<file::Type, String>,
    video_only_file_type: file::Type,
    video_resolution: video::Resolution,
}

#[derive(Debug, Default)]
pub struct Progress {
    eta: String,
    log: String,
    percentage: Option<f64>,
    sleep_countdown: Option<u64>,
    speed: String,
}

impl Entry {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    pub const fn audio_bitrate(&self) -> Option<f64> {
        self.audio_bitrate
    }

    pub const fn set_audio_bitrate(&mut self, value: Option<f64>) {
        self.audio_bitrate = value;
    }

    pub const fn audio_format(&self) -> Option<&file::Format> {
        self.audio_format.as_ref()
    }

    pub fn set_audio_format(&mut self, value: Option<file::Format>) {
        self.audio_format = value;
    }

    pub const fn credential(&self) -> Option<&keyring::Credential> {
        self.credential.as_ref()
    }

    pub fn set_credential(&mut self, value: Option<keyring::Credential>) {
        self.credential = value;
    }

    fn ensure_path_size(&mut self) {
        const MAX_DOT_EXTENSION_LENGTH: usize = 15;
        const MAX_PATH_LENGTH: usize = if cfg!(windows) { 259 } else { 4095 };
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
            self.truncate_save_filename(length - excess, |_| 1);
            return;
        }
        if self.save_folder.to_string_lossy().chars().count() > excess {
            self.save_folder = dirs::download_dir().unwrap_or_default();
        }
    }

    pub const fn export_description(&self) -> bool {
        self.export_description
    }

    pub const fn set_export_description(&mut self, value: bool) {
        self.export_description = value;
    }

    pub const fn file_type(&self) -> file::Type {
        self.file_type
    }

    pub const fn set_file_type(&mut self, value: file::Type) {
        self.file_type = value;
    }

    fn has_leftover_files(&self) -> Result<bool, io::Error> {
        let prefix = if cfg!(windows) {
            self.save_filename.to_lowercase()
        } else {
            self.save_filename.clone()
        };
        let mut has_media_file = false;
        let mut has_subtitle_file = false;
        for item in fs::read_dir(&self.save_folder)?.flatten() {
            let mut name = item.file_name().to_string_lossy().into_owned();
            if cfg!(windows) {
                name = name.to_lowercase();
            }
            let Some(suffix) = name
                .strip_prefix(&prefix)
                .filter(|suffix| suffix.starts_with('.') && item.path().is_file())
            else {
                continue;
            };
            if suffix.contains(".part") {
                return Ok(true);
            }
            if [".vtt", ".srt", ".ass", ".lrc", ".srv3", ".ttml"]
                .iter()
                .any(|extension| suffix.ends_with(extension))
            {
                has_subtitle_file = true;
            } else {
                has_media_file |= file::Type::VARIANTS.iter().any(|file_type| {
                    (self.file_type.is_generic() || *file_type == self.file_type)
                        && suffix == file_type.dot_extension()
                });
            }
        }
        Ok(has_subtitle_file && !has_media_file)
    }

    pub fn path(&self) -> PathBuf {
        self.save_folder.join(format!(
            "{}{}",
            self.save_filename,
            self.file_type.dot_extension()
        ))
    }

    pub const fn playlist_position(&self) -> Option<u64> {
        self.playlist_position
    }

    pub const fn set_playlist_position(&mut self, value: Option<u64>) {
        self.playlist_position = value;
    }

    pub const fn postprocessing_argument(&self) -> Option<&postprocessing::Argument> {
        self.postprocessing_argument.as_ref()
    }

    pub fn set_postprocessing_argument(&mut self, value: Option<postprocessing::Argument>) {
        self.postprocessing_argument = value;
    }

    pub const fn requires_playlist_items(&self) -> bool {
        self.requires_playlist_items
    }

    pub const fn set_requires_playlist_items(&mut self, value: bool) {
        self.requires_playlist_items = value;
    }

    pub fn save_filename(&self) -> &str {
        &self.save_filename
    }

    pub fn set_save_filename(&mut self, value: impl Into<String>) {
        const MAX_FILENAME_BYTES: usize = 200;
        self.save_filename = value.into();
        self.truncate_save_filename(MAX_FILENAME_BYTES, char::len_utf8);
        self.ensure_path_size();
    }

    pub fn save_folder(&self) -> &Path {
        &self.save_folder
    }

    pub fn set_save_folder(&mut self, value: impl Into<PathBuf>) {
        self.save_folder = value.into();
        self.ensure_path_size();
    }

    pub const fn split_chapters(&self) -> bool {
        self.split_chapters
    }

    pub const fn set_split_chapters(&mut self, value: bool) {
        self.split_chapters = value;
    }

    pub fn subtitle_languages(&self) -> &[subtitle::Language] {
        &self.subtitle_languages
    }

    pub fn set_subtitle_languages(&mut self, value: Vec<subtitle::Language>) {
        self.subtitle_languages = value;
    }

    pub const fn time_frame(&self) -> Option<&file::TimeFrame> {
        self.time_frame.as_ref()
    }

    pub const fn set_time_frame(&mut self, value: Option<file::TimeFrame>) {
        self.time_frame = value;
    }

    fn truncate_save_filename(&mut self, max_length: usize, char_length: fn(char) -> usize) {
        let mut suffix_start = if self.save_filename.ends_with(']')
            && let Some(start) = self.save_filename.rfind(" [")
        {
            start
        } else {
            self.save_filename.len()
        };
        let mut length: usize = self
            .save_filename
            .split_at(suffix_start)
            .1
            .chars()
            .map(char_length)
            .sum();
        if length > max_length {
            suffix_start = self.save_filename.len();
            length = 0;
        }
        for (index, c) in self.save_filename.split_at(suffix_start).0.char_indices() {
            length += char_length(c);
            if length > max_length {
                self.save_filename.replace_range(index..suffix_start, "");
                break;
            }
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn set_url(&mut self, value: impl Into<String>) {
        self.url = value.into();
    }

    pub const fn video_format(&self) -> Option<&file::Format> {
        self.video_format.as_ref()
    }

    pub fn set_video_format(&mut self, value: Option<file::Format>) {
        self.video_format = value;
    }

    pub const fn video_resolution(&self) -> Option<&video::Resolution> {
        self.video_resolution.as_ref()
    }

    pub const fn set_video_resolution(&mut self, value: Option<video::Resolution>) {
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
    pub const fn max_number_of_active_downloads(&self) -> i32 {
        self.max_number_of_active_downloads
    }

    pub fn set_max_number_of_active_downloads(&mut self, value: i32) {
        self.max_number_of_active_downloads = if MAX_ACTIVE_DOWNLOADS_RANGE.contains(&value) {
            value
        } else {
            5
        };
    }

    pub const fn overwrite_existing_files(&self) -> bool {
        self.overwrite_existing_files
    }

    pub const fn set_overwrite_existing_files(&mut self, value: bool) {
        self.overwrite_existing_files = value;
    }

    pub const fn prevent_suspend(&self) -> bool {
        self.prevent_suspend
    }

    pub const fn set_prevent_suspend(&mut self, value: bool) {
        self.prevent_suspend = value;
    }

    pub const fn speed_limit(&self) -> Option<i32> {
        self.speed_limit
    }

    pub fn set_speed_limit(&mut self, value: Option<i32>) {
        self.speed_limit = value.filter(|value| SPEED_LIMIT_RANGE.contains(value));
    }

    pub const fn translate_metadata_and_chapters(&self) -> bool {
        self.translate_metadata_and_chapters
    }

    pub const fn set_translate_metadata_and_chapters(&mut self, value: bool) {
        self.translate_metadata_and_chapters = value;
    }

    pub const fn use_part_files(&self) -> bool {
        self.use_part_files
    }

    pub const fn set_use_part_files(&mut self, value: bool) {
        self.use_part_files = value;
    }

    pub const fn use_sponsorblock(&self) -> bool {
        self.use_sponsorblock
    }

    pub const fn set_use_sponsorblock(&mut self, value: bool) {
        self.use_sponsorblock = value;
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
            speed_limit: None,
            translate_metadata_and_chapters: true,
            use_part_files: true,
            use_sponsorblock: false,
            ytdlp_arguments: String::new(),
        }
    }
}

impl PreviousOptions {
    pub const fn audio_bitrate(&self) -> f64 {
        self.audio_bitrate
    }

    pub const fn set_audio_bitrate(&mut self, value: f64) {
        self.audio_bitrate = value;
    }

    pub const fn audio_format_ids(&self) -> &HashMap<file::Type, String> {
        &self.audio_format_ids
    }

    pub fn set_audio_format_ids(&mut self, value: HashMap<file::Type, String>) {
        self.audio_format_ids = value;
    }

    pub const fn audio_only_file_type(&self) -> file::Type {
        self.audio_only_file_type
    }

    pub const fn set_audio_only_file_type(&mut self, value: file::Type) {
        self.audio_only_file_type = value;
    }

    pub const fn download_immediately_as_audio(&self) -> bool {
        self.download_immediately_as_audio
    }

    pub const fn set_download_immediately_as_audio(&mut self, value: bool) {
        self.download_immediately_as_audio = value;
    }

    pub const fn download_immediately_as_video(&self) -> bool {
        self.download_immediately_as_video
    }

    pub const fn set_download_immediately_as_video(&mut self, value: bool) {
        self.download_immediately_as_video = value;
    }

    pub const fn export_description(&self) -> bool {
        self.export_description
    }

    pub const fn set_export_description(&mut self, value: bool) {
        self.export_description = value;
    }

    pub const fn export_m3u(&self) -> bool {
        self.export_m3u
    }

    pub const fn set_export_m3u(&mut self, value: bool) {
        self.export_m3u = value;
    }

    pub const fn full_file_type(&self) -> file::Type {
        self.full_file_type
    }

    pub const fn set_full_file_type(&mut self, value: file::Type) {
        self.full_file_type = value;
    }

    pub const fn number_titles(&self) -> bool {
        self.number_titles
    }

    pub const fn set_number_titles(&mut self, value: bool) {
        self.number_titles = value;
    }

    pub fn postprocessing_argument_names(&self) -> &[String] {
        &self.postprocessing_argument_names
    }

    pub fn set_postprocessing_argument_names(&mut self, value: Vec<String>) {
        self.postprocessing_argument_names = value;
    }

    pub const fn reverse_download_order(&self) -> bool {
        self.reverse_download_order
    }

    pub const fn set_reverse_download_order(&mut self, value: bool) {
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

    pub const fn split_chapters(&self) -> bool {
        self.split_chapters
    }

    pub const fn set_split_chapters(&mut self, value: bool) {
        self.split_chapters = value;
    }

    pub fn subtitle_languages(&self) -> &[subtitle::Language] {
        &self.subtitle_languages
    }

    pub fn set_subtitle_languages(&mut self, value: Vec<subtitle::Language>) {
        self.subtitle_languages = value;
    }

    pub const fn video_format_ids(&self) -> &HashMap<file::Type, String> {
        &self.video_format_ids
    }

    pub fn set_video_format_ids(&mut self, value: HashMap<file::Type, String>) {
        self.video_format_ids = value;
    }

    pub const fn video_only_file_type(&self) -> file::Type {
        self.video_only_file_type
    }

    pub const fn set_video_only_file_type(&mut self, value: file::Type) {
        self.video_only_file_type = value;
    }

    pub const fn video_resolution(&self) -> &video::Resolution {
        &self.video_resolution
    }

    pub const fn set_video_resolution(&mut self, value: video::Resolution) {
        self.video_resolution = value;
    }
}

impl Default for PreviousOptions {
    fn default() -> Self {
        Self {
            audio_bitrate: f64::MAX,
            audio_format_ids: file::Type::VARIANTS
                .iter()
                .map(|file_type| (*file_type, file::BEST_AUDIO_ID.to_owned()))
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
            video_format_ids: file::Type::VARIANTS
                .iter()
                .map(|file_type| {
                    let id = if file_type.is_audio() {
                        file::NONE_VIDEO_ID
                    } else {
                        file::BEST_VIDEO_ID
                    };
                    (*file_type, id.to_owned())
                })
                .collect(),
            video_only_file_type: file::Type::Mp4,
            video_resolution: video::Resolution::default(),
        }
    }
}

impl Progress {
    pub fn from_transfer(
        downloaded_bytes: f64,
        total_bytes: Option<f64>,
        speed: f64,
        eta: Option<f64>,
    ) -> Self {
        Self {
            eta: eta.filter(|eta| *eta >= 0.0).map_or_default(human::eta),
            log: String::new(),
            percentage: total_bytes
                .filter(|total| *total > 0.0)
                .map(|total| (downloaded_bytes / total * 100.0).min(100.0)),
            sleep_countdown: None,
            speed: human::speed(speed),
        }
    }

    pub fn eta(&self) -> &str {
        &self.eta
    }

    pub fn log(&self) -> &str {
        &self.log
    }

    pub fn set_log(&mut self, value: impl Into<String>) {
        self.log = value.into();
    }

    pub const fn percentage(&self) -> Option<f64> {
        self.percentage
    }

    pub const fn sleep_countdown(&self) -> Option<u64> {
        self.sleep_countdown
    }

    pub const fn set_sleep_countdown(&mut self, value: Option<u64>) {
        self.sleep_countdown = value;
    }

    pub fn speed(&self) -> &str {
        &self.speed
    }
}

impl From<aria2::Progress> for Progress {
    fn from(value: aria2::Progress) -> Self {
        Self::from_transfer(
            value.downloaded_bytes(),
            Some(value.total_bytes()),
            value.speed(),
            Some(value.eta()),
        )
    }
}

impl From<ytdlp::Progress> for Progress {
    fn from(value: ytdlp::Progress) -> Self {
        Self::from_transfer(
            value.downloaded_bytes(),
            value.total_bytes(),
            value.speed(),
            value.eta(),
        )
    }
}

pub fn run(
    entry: &Entry,
    progress: &ProgressCallback,
    cancellation_token: &process::CancellationToken,
) -> Result<PathBuf, Error> {
    let aria2_options = aria2::Options::load()?;
    let discovery_options = discovery::Options::load()?;
    let download_options = Options::load()?;
    let network_options = network::Options::load()?;
    let postprocessing_options = postprocessing::Options::load()?;
    if entry.path().exists() && !download_options.overwrite_existing_files() {
        return Err(Error::FileExists);
    }
    fs::create_dir_all(entry.save_folder())?;
    let file_type = entry.file_type();
    let subtitle_type = discovery_options.preferred_subtitle_format();
    let is_youtube = Url::parse(entry.url()).is_ok_and(|url| {
        url.host_str()
            .is_some_and(|host| host.contains("youtube") || host == "youtu.be")
    });
    let output_name = entry
        .save_filename()
        .replace('%', "%%")
        .replace('$', "$%(p|)s%(p|)s");
    let output_folder = PathBuf::from(
        entry
            .save_folder()
            .to_str()
            .unwrap_or_default()
            .replace('%', "%%")
            .replace('$', "$%(p|)s%(p|)s"),
    );
    let mut additional: Vec<OsString> = vec![
        "--verbose".into(),
        "--progress".into(),
        "--newline".into(),
        "--progress-template".into(),
        format!("{}%(progress)j", ytdlp::PROGRESS_PREFIX).into(),
        "--progress-delta".into(),
        ".75".into(),
        "--no-mtime".into(),
        "--no-embed-info-json".into(),
        "--paths".into(),
        entry.save_folder().into(),
        "--paths".into(),
        OsString::from_iter([OsStr::new("temp:"), entry.save_folder().as_os_str()]),
        "--output".into(),
        output_folder.join(format!("{output_name}.%(ext)s")).into(),
        "--output".into(),
        OsString::from_iter([
            OsStr::new("chapter:"),
            output_folder
                .join(format!("%(section_number)03d - {output_name}.%(ext)s"))
                .as_os_str(),
        ]),
        "--print".into(),
        "after_move:filepath".into(),
    ];
    if is_youtube {
        additional.push("-t".into());
        additional.push("sleep".into());
    }
    if entry.requires_playlist_items()
        && let Some(position) = entry.playlist_position()
    {
        additional.push("--playlist-items".into());
        additional.push(position.to_string().into());
    }
    if subtitle_type == subtitle::Type::Srt && ytdlp::plugins_path().is_some() {
        additional.push("--use-postprocessor".into());
        additional.push("srt_fix".into());
    }
    if download_options.overwrite_existing_files() && !entry.has_leftover_files()? {
        additional.push("--force-overwrites".into());
    } else {
        additional.push("--no-force-overwrites".into());
    }
    if discovery_options.limit_characters() {
        additional.push("--windows-filenames".into());
    }
    let mut format_sort = Vec::new();
    match discovery_options.preferred_video_codec() {
        video::Codec::Any => {}
        video::Codec::Av01 => format_sort.push("+vcodec:av01,res"),
        video::Codec::H264 => format_sort.push("+vcodec:h264,res"),
        video::Codec::H265 => format_sort.push("+vcodec:h265,res"),
        video::Codec::Vp9 => format_sort.push("+vcodec:vp9,res"),
    }
    match discovery_options.preferred_audio_codec() {
        audio::Codec::Aac => format_sort.push("+acodec:aac,quality"),
        audio::Codec::Any => {}
        audio::Codec::Flac => format_sort.push("+acodec:flac,quality"),
        audio::Codec::Mp3 => format_sort.push("+acodec:mp3,quality"),
        audio::Codec::Opus => format_sort.push("+acodec:opus,quality"),
        audio::Codec::Wav => format_sort.push("+acodec:wav,quality"),
    }
    match discovery_options.preferred_frame_rate() {
        video::FrameRate::Any => {}
        video::FrameRate::Fps24 => format_sort.push("+fps:24"),
        video::FrameRate::Fps30 => format_sort.push("+fps:30"),
        video::FrameRate::Fps60 => format_sort.push("+fps:60"),
    }
    if file_type.should_recode() && discovery_options.preferred_video_codec() == video::Codec::Any {
        if file_type == file::Type::Webm {
            format_sort.push("+vcodec:vp9");
        } else {
            format_sort.push("+vcodec:h264");
        }
    }
    if !format_sort.is_empty() {
        additional.push("--format-sort".into());
        additional.push(format_sort.join(",").into());
    }
    if !download_options.use_part_files() {
        additional.push("--no-part".into());
    }
    if download_options.use_sponsorblock() && entry.time_frame().is_none() {
        additional.push("--sponsorblock-remove".into());
        additional.push("default".into());
    }
    if let Some(limit) = download_options.speed_limit() {
        additional.push("--limit-rate".into());
        additional.push(format!("{limit}K").into());
    }
    let proxy_url = network::proxy_url()?;
    if !proxy_url.is_empty() {
        additional.push("--proxy".into());
        additional.push(proxy_url.as_str().into());
    }
    if network_options.cookies_browser() != cookies::Browser::None {
        additional.push("--cookies-from-browser".into());
        additional.push(
            network_options
                .cookies_browser()
                .to_argument_string()
                .into(),
        );
    }
    if network_options.cookies_browser() == cookies::Browser::None
        && network_options.cookies_path().is_file()
    {
        additional.push("--cookies".into());
        additional.push(network_options.cookies_path().into());
    }
    let mut extractor_arguments = if network_options.has_cookies() {
        ytdlp::YOUTUBE_COOKIES_PLAYER_CLIENTS.to_owned()
    } else {
        String::new()
    };
    if download_options.translate_metadata_and_chapters()
        && let Some(language) = ytdlp::normalize_youtube_language(
            translation::Options::load()?.language(),
        )
        .or_else(|| {
            let locale = sys_locale::get_locale()?;
            ytdlp::normalize_youtube_language(&locale)
        })
    {
        if extractor_arguments.is_empty() {
            extractor_arguments.push_str("youtube:");
        } else {
            extractor_arguments.push(';');
        }
        extractor_arguments.push_str("lang=");
        extractor_arguments.push_str(language);
    }
    if !extractor_arguments.is_empty() {
        additional.push("--extractor-args".into());
        additional.push(extractor_arguments.into());
    }
    if postprocessing_options.embed_metadata() {
        additional.push("--embed-metadata".into());
        if let Some(position) = entry.playlist_position() {
            additional.push("--postprocessor-args".into());
            additional.push(format!("Metadata+ffmpeg:-metadata track={position}").into());
        }
    }
    if postprocessing_options.remove_source_data() && ytdlp::plugins_path().is_some() {
        additional.push("--use-postprocessor".into());
        additional.push("remove_source_data:when=after_move".into());
    }
    if postprocessing_options.embed_thumbnails() {
        if file_type.supports_thumbnails() {
            additional.push("--embed-thumbnail".into());
        } else {
            additional.push("--write-thumbnail".into());
        }
        additional.push("--convert-thumbnails".into());
        additional.push("jpg".into());
        if postprocessing_options.crop_audio_thumbnails() && file_type.is_audio() {
            additional.push("--exec".into());
            additional.push(
                format!(
                    "before_dl:\"{}\" -y -i %(thumbnails.-1.filepath)q -vf crop=\"'if(gt(ih,iw),iw,ih)':'if(gt(iw,ih),ih,iw)'\" %(thumbnails.-1.filepath&{{}}.tmp.jpg|)q",
                    ffmpeg::executable_path().display()
                )
                .into(),
            );
            additional.push("--exec".into());
            if cfg!(windows) {
                additional.push("before_dl:del %(thumbnails.-1.filepath)q".into());
                additional.push("--exec".into());
                additional.push(
                    "before_dl:move %(thumbnails.-1.filepath&{}.tmp.jpg|)q %(thumbnails.-1.filepath)q"
                        .into(),
                );
            } else {
                additional.push("before_dl:rm %(thumbnails.-1.filepath)q".into());
                additional.push("--exec".into());
                additional.push(
                    "before_dl:mv %(thumbnails.-1.filepath&{}.tmp.jpg|)q %(thumbnails.-1.filepath)q"
                        .into(),
                );
            }
        }
    }
    if postprocessing_options.embed_chapters() {
        additional.push("--embed-chapters".into());
    }
    if aria2_options.use_aria() && !proxy_url.to_ascii_lowercase().starts_with("socks") {
        additional.push("--downloader".into());
        additional.push(aria2::executable_path().into());
        additional.push("--downloader-args".into());
        additional.push(
            format!(
                "aria2c:--summary-interval={} --enable-color=false -x {} -k {}M",
                if cfg!(windows) { "0" } else { "1" },
                aria2_options.max_connections_per_server(),
                aria2_options.min_split_size()
            )
            .into(),
        );
        additional.push("--concurrent-fragments".into());
        additional.push("8".into());
    }
    if file_type.is_audio() {
        additional.push("--extract-audio".into());
        additional.push("--audio-quality".into());
        additional.push("0".into());
        if !file_type.is_generic() {
            additional.push("--audio-format".into());
            if file_type == file::Type::Ogg {
                additional.push("vorbis".into());
            } else {
                additional.push(file_type.dot_extension().trim_start_matches('.').into());
            }
        }
    }
    if file_type.is_video() && !file_type.is_generic() {
        additional.push("--remux-video".into());
        additional.push(file_type.dot_extension().trim_start_matches('.').into());
        if file_type.should_recode() {
            additional.push("--recode-video".into());
            additional.push(file_type.dot_extension().trim_start_matches('.').into());
        }
    }
    let audio_format = entry
        .audio_format()
        .filter(|format| format.id() != file::NONE_AUDIO_ID);
    let avoid_opus = cfg!(windows)
        && discovery_options.preferred_audio_codec() == audio::Codec::Any
        && !matches!(file_type, file::Type::Opus | file::Type::Webm);
    let best_audio = if avoid_opus {
        "(bestaudio[acodec!=opus]/bestaudio)"
    } else {
        "bestaudio"
    };
    let audio_selector = entry.audio_bitrate().map_or_else(
        || {
            audio_format.map_or_default(|format| match format.id() {
                file::BEST_AUDIO_ID => best_audio.to_owned(),
                file::WORST_AUDIO_ID => "worstaudio".to_owned(),
                id => id.to_owned(),
            })
        },
        |bitrate| {
            if bitrate == f64::MAX {
                best_audio.to_owned()
            } else if bitrate == -1.0 {
                "worstaudio".to_owned()
            } else {
                let no_opus = if avoid_opus { "[acodec!=opus]" } else { "" };
                format!(
                    "(bestaudio[abr={bitrate}]{no_opus}/bestaudio[abr<={bitrate}]{no_opus}/bestaudio)"
                )
            }
        },
    );
    let mut format_string = String::new();
    let mut audio_handled = false;
    let video_format = entry
        .video_format()
        .filter(|format| format.id() != file::NONE_VIDEO_ID);
    if let Some(format) = video_format {
        if !file_type.is_audio() {
            format_string = match format.id() {
                file::BEST_VIDEO_ID => "bestvideo*".to_owned(),
                file::WORST_VIDEO_ID => "worstvideo*".to_owned(),
                id => id.to_owned(),
            };
        }
        if file_type.is_audio()
            && audio_format.is_none()
            && (format.kind() == file::Kind::Audio
                || format.bitrate().is_some()
                || format.audio_language().is_some()
                || format.audio_codec().is_some())
        {
            format_string = format.id().to_owned();
        }
    }
    if video_format.is_none()
        && let Some(resolution) = entry.video_resolution()
        && !file_type.is_audio()
    {
        let audio = if audio_selector.is_empty() {
            String::new()
        } else {
            format!("+{audio_selector}")
        };
        format_string = if *resolution == video::Resolution::best() {
            format!("bestvideo*{audio}")
        } else if *resolution == video::Resolution::worst() {
            format!("worstvideo*{audio}")
        } else {
            let height = resolution.height();
            format!(
                "bestvideo*[height={height}]{audio}/bestvideo*[width={height}]{audio}/bestvideo*[height<={height}]{audio}/bestvideo*[width<={height}]{audio}/bestvideo*{audio}"
            )
        };
        audio_handled = !audio_selector.is_empty();
    }
    if !audio_handled && !audio_selector.is_empty() {
        if !format_string.is_empty() {
            format_string.push('+');
            format_string.push_str(&audio_selector);
        } else if file_type.is_video()
            && let Some(format) = audio_format
        {
            format_string = format!(
                "{}+{audio_selector}",
                if format.id() == file::WORST_AUDIO_ID {
                    "worstvideo*"
                } else {
                    "bestvideo*"
                }
            );
        } else {
            format_string = audio_selector;
        }
    }
    if !format_string.is_empty() {
        if format_string
            .rsplit('/')
            .next()
            .is_some_and(|fallback| fallback.contains('+'))
        {
            if format_string.starts_with("worst") {
                format_string.push_str("/worst");
            } else {
                format_string.push_str("/best");
            }
        }
        additional.push("--format".into());
        additional.push(format_string.into());
    }
    if !entry.subtitle_languages().is_empty() {
        let mut languages = String::new();
        for language in entry.subtitle_languages() {
            languages.push_str(language.language());
            languages.push(',');
        }
        languages.push_str("-live_chat");
        additional.push("--sub-langs".into());
        additional.push(languages.into());
        if is_youtube {
            let delay = if discovery_options.include_auto_generated_subtitles()
                && entry
                    .subtitle_languages()
                    .iter()
                    .any(subtitle::Language::is_auto_generated)
            {
                Some("60")
            } else if entry.subtitle_languages().len() >= 3 {
                Some("30")
            } else {
                None
            };
            if let Some(delay) = delay {
                additional.push("--sleep-subtitles".into());
                additional.push(delay.into());
            }
        }
        additional.push("--write-subs".into());
        if discovery_options.include_auto_generated_subtitles() {
            additional.push("--write-auto-subs".into());
        }
        let format = match subtitle_type {
            subtitle::Type::Any | subtitle::Type::Vtt => "vtt",
            subtitle::Type::Ass => "ass",
            subtitle::Type::Lrc => "lrc",
            subtitle::Type::Srt => "srt",
            subtitle::Type::Srv3 => "srv3",
            subtitle::Type::Ttml => "ttml",
        };
        additional.push("--sub-format".into());
        additional
            .push(format!("{format}{}/best", if format == "vtt" { "" } else { "/vtt" }).into());
        if !matches!(subtitle_type, subtitle::Type::Srv3 | subtitle::Type::Ttml) {
            additional.push("--convert-subs".into());
            additional.push(format.into());
        }
        if postprocessing_options.embed_subtitles() && file_type.supports_subtitle(&subtitle_type) {
            additional.push("--embed-subs".into());
            additional.push("--compat-options".into());
            additional.push("no-keep-subs".into());
        }
    }
    if entry.split_chapters() {
        additional.push("--split-chapters".into());
        additional.push("--postprocessor-args".into());
        if file_type == file::Type::Flac {
            additional.push("SplitChapters:-map_metadata 0 -map_chapters -1 -c:a flac".into());
        } else {
            additional.push("SplitChapters:-map_metadata 0 -map_chapters -1".into());
        }
    }
    if entry.export_description() {
        additional.push("--write-description".into());
    }
    additional.push("--postprocessor-args".into());
    if let Some(argument) = entry.postprocessing_argument() {
        if argument.executable() == postprocessing::Executable::FFmpeg
            && argument.step() == postprocessing::Step::None
        {
            additional.push(
                format!(
                    "{} -threads {}",
                    argument.to_argument_string(),
                    postprocessing_options.threads()
                )
                .into(),
            );
        } else {
            additional.push(argument.to_argument_string().into());
        }
    } else {
        additional.push(format!("ffmpeg:-threads {}", postprocessing_options.threads()).into());
    }
    if let Some(time_frame) = entry.time_frame() {
        let range = time_frame.to_argument_string();
        additional.push("--use-postprocessor".into());
        additional.push("FFmpegCopyStream:when=post_process".into());
        additional.push("--postprocessor-args".into());
        if file_type.is_audio() {
            additional.push(
                format!(
                    "CopyStream:-threads {} {range}",
                    postprocessing_options.threads()
                )
                .into(),
            );
        } else {
            additional.push(format!("CopyStream+ffmpeg_i:{range}").into());
        }
    }
    let skipped_lines = AtomicI32::new(0);
    let output = process::run(
        ytdlp::executable_path(),
        ytdlp::arguments(
            entry.url(),
            entry.credential(),
            additional,
            download_options.ytdlp_arguments(),
        ),
        Some(&|line| {
            if skipped_lines.load(Ordering::Relaxed) > 0 {
                skipped_lines.fetch_sub(1, Ordering::Relaxed);
                return;
            }
            if line.trim().is_empty() {
                return;
            }
            if line.starts_with(" ***") {
                skipped_lines.store(4, Ordering::Relaxed);
                return;
            }
            if let Some(mut transfer) = ytdlp::Progress::from_line(line)
                .map(Progress::from)
                .or_else(|| aria2::Progress::from_line(line).map(Progress::from))
            {
                transfer.set_log(line);
                progress(&transfer);
            } else if let Some(seconds) = line
                .strip_prefix("[download] Sleeping ")
                .and_then(|rest| rest.split_once(" second"))
                .and_then(|(seconds, _)| seconds.parse::<f64>().ok())
            {
                let seconds = seconds.to_u64().unwrap_or_default();
                let mut sleeping = Progress::default();
                sleeping.set_log(line);
                sleeping.set_sleep_countdown(Some(seconds));
                progress(&sleeping);
                for tick in 1..=seconds * 10 {
                    if cancellation_token.is_cancelled() {
                        return;
                    }
                    thread::sleep(Duration::from_millis(100));
                    if tick % 10 == 0 {
                        let mut countdown = Progress::default();
                        countdown.set_sleep_countdown(
                            Some(seconds - tick / 10).filter(|remaining| *remaining > 0),
                        );
                        progress(&countdown);
                    }
                }
            } else {
                let mut message = Progress::default();
                message.set_log(line);
                progress(&message);
            }
        }),
        cancellation_token,
    )?;
    if !output.status.success() {
        return Err(Error::Failed(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .unwrap_or_else(|| entry.path()))
}
