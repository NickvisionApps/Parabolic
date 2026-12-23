use crate::{
    aria2, audio, cookies, discovery, extractor, ffmpeg, file, history, keyring, postprocessing,
    recovery, subtitle, translation, video, ytdlp,
};
use lofty::{
    config::{ParseOptions, WriteOptions},
    file::AudioFile,
    flac::FlacFile,
    id3::v2::{FrameId, Id3v2Tag},
    iff::wav::WavFile,
    mp4::{AtomIdent, Mp4File},
    mpeg::MpegFile,
    ogg::{OpusFile, VorbisFile, tag::VorbisComments},
};
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    ffi::{OsStr, OsString},
    fs, mem,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{self, AtomicU32},
    },
    time::Duration,
};
use tokio::{sync::mpsc, task, time};
use tokio_util::sync::CancellationToken;
use url::Url;

const MAX_DOT_EXTENSION_LENGTH: usize = 15;
const MAX_FILENAME_BYTES: usize = 200;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    History(#[from] history::Error),
    #[error(transparent)]
    Recovery(#[from] recovery::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Entry {
    audio_bitrate: Option<f64>,
    audio_format: Option<file::Format>,
    #[serde(skip)]
    cancellation_token: CancellationToken,
    credential: Option<keyring::Credential>,
    export_description: bool,
    file_type: file::Type,
    #[serde(skip)]
    path: PathBuf,
    playlist_position: Option<i64>,
    postprocessing_argument: Option<postprocessing::Argument>,
    requires_playlist_items: bool,
    save_filename: String,
    save_folder: PathBuf,
    split_chapters: bool,
    #[serde(skip)]
    status: Status,
    subtitle_languages: Vec<subtitle::Language>,
    time_frame: Option<file::TimeFrame>,
    url: String,
    video_format: Option<file::Format>,
    video_resolution: Option<video::Resolution>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Added {
        id: u32,
        path: PathBuf,
        status: Status,
        url: String,
    },
    Completed {
        id: u32,
        log: String,
        path: PathBuf,
        show_notification: bool,
        status: Status,
    },
    ProgressChanged {
        id: u32,
        progress: Progress,
    },
    Retried {
        id: u32,
    },
    StartedFromQueue {
        id: u32,
    },
    Stopped {
        id: u32,
    },
}

#[derive(Debug, Clone)]
pub struct Manager {
    sender: mpsc::UnboundedSender<Event>,
    state: Arc<Mutex<ManagerState>>,
}

#[derive(Debug)]
struct ManagerState {
    aria2_options: aria2::Options,
    completed: BTreeMap<u32, Entry>,
    discovery_options: discovery::Options,
    download_options: Options,
    downloading: BTreeMap<u32, Entry>,
    extractor_options: extractor::Options,
    history_options: history::Options,
    postprocessing_options: postprocessing::Options,
    queued: BTreeMap<u32, Entry>,
    translator: translation::Translator,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    eta: i32,
    log: String,
    speed: f64,
    value: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    Error,
    #[default]
    Queued,
    Running,
    Stopped,
    Success,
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
            .saturating_sub(if cfg!(windows) { 259 } else { 4095 });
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

    pub fn playlist_position(&self) -> Option<i64> {
        self.playlist_position
    }

    pub fn set_playlist_position(&mut self, value: Option<i64>) {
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
        self.save_filename.truncate(
            self.save_filename
                .char_indices()
                .find(|(index, c)| index + c.len_utf8() > MAX_FILENAME_BYTES)
                .map_or(self.save_filename.len(), |(index, _)| index),
        );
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
            cancellation_token: CancellationToken::new(),
            credential: None,
            export_description: false,
            file_type: file::Type::Mp4,
            path: PathBuf::new(),
            playlist_position: None,
            postprocessing_argument: None,
            requires_playlist_items: false,
            save_filename: String::new(),
            save_folder: PathBuf::new(),
            split_chapters: false,
            status: Status::Queued,
            subtitle_languages: Vec::new(),
            time_frame: None,
            url: String::new(),
            video_format: None,
            video_resolution: None,
        }
    }
}

impl Manager {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sender: mpsc::UnboundedSender<Event>,
        aria2_options: aria2::Options,
        discovery_options: discovery::Options,
        download_options: Options,
        extractor_options: extractor::Options,
        history_options: history::Options,
        postprocessing_options: postprocessing::Options,
        translation_options: translation::Options,
    ) -> Self {
        Self {
            sender,
            state: Arc::new(Mutex::new(ManagerState {
                aria2_options,
                completed: BTreeMap::new(),
                discovery_options,
                download_options,
                downloading: BTreeMap::new(),
                extractor_options,
                history_options,
                postprocessing_options,
                queued: BTreeMap::new(),
                translator: translation::Translator::new(&translation_options),
            })),
        }
    }

    pub async fn add(&self, entry: Entry, exclude_from_history: bool) -> Result<(), Error> {
        self.add_all(vec![entry], exclude_from_history).await
    }

    pub async fn add_all(
        &self,
        entries: Vec<Entry>,
        exclude_from_history: bool,
    ) -> Result<(), Error> {
        static NEXT_ID: AtomicU32 = AtomicU32::new(1);
        let mut items = Vec::new();
        let mut records = Vec::new();
        let mut started = Vec::new();
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            for mut entry in entries {
                let id = NEXT_ID.fetch_add(1, atomic::Ordering::Relaxed);
                entry.cancellation_token = CancellationToken::new();
                entry.path = entry.save_folder.join(format!(
                    "{}{}",
                    entry.save_filename,
                    entry.file_type.dot_extension()
                ));
                items.push(recovery::Item::new(id, entry.clone()));
                if !exclude_from_history {
                    let mut record = history::Record::new(entry.url.clone());
                    record.set_title(entry.path.file_stem().unwrap_or_default().to_string_lossy());
                    record.set_path(entry.path.clone());
                    records.push(record);
                }
                if state.downloading.len()
                    < usize::try_from(state.download_options.max_number_of_active_downloads())
                        .unwrap_or(1)
                {
                    entry.status = Status::Running;
                    let _ = self.sender.send(Event::Added {
                        id,
                        path: entry.path.clone(),
                        status: entry.status,
                        url: entry.url.clone(),
                    });
                    state.downloading.insert(id, entry);
                    started.push(id);
                } else {
                    entry.status = Status::Queued;
                    let _ = self.sender.send(Event::Added {
                        id,
                        path: entry.path.clone(),
                        status: entry.status,
                        url: entry.url.clone(),
                    });
                    state.queued.insert(id, entry);
                }
            }
        }
        recovery::Store::new()
            .await?
            .add_or_update_all(&items)
            .await?;
        let history_options = {
            self.state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .history_options
                .clone()
        };
        history::Store::new(history_options)
            .await?
            .add_or_update_all(&records)
            .await?;
        for id in started {
            self.start(id);
        }
        Ok(())
    }

    pub fn clear_completed(&self) -> Vec<u32> {
        mem::take(
            &mut self
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .completed,
        )
        .into_keys()
        .collect()
    }

    pub fn clear_queued(&self) -> Vec<u32> {
        mem::take(
            &mut self
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .queued,
        )
        .into_keys()
        .collect()
    }

    pub fn completed_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .completed
            .len()
    }

    pub fn downloading_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .downloading
            .len()
    }

    pub fn failed_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .completed
            .values()
            .filter(|download| download.status == Status::Error)
            .count()
    }

    pub fn queued_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .queued
            .len()
    }

    pub async fn recover_all(&self) -> Result<(), Error> {
        let store = recovery::Store::new().await?;
        let mut entries = Vec::new();
        for item in store.get_all().await? {
            entries.push(if item.credential_required() {
                store.get(item.id()).await?.entry().clone()
            } else {
                item.entry().clone()
            });
        }
        store.clear().await?;
        self.add_all(entries, false).await
    }

    pub async fn retry(&self, id: u32) -> Result<bool, Error> {
        let Some(entry) = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .completed
            .remove(&id)
        else {
            return Ok(false);
        };
        let _ = self.sender.send(Event::Retried { id });
        self.add(entry, true).await?;
        Ok(true)
    }

    pub async fn retry_failed(&self) -> Result<(), Error> {
        let failed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let (failed, completed): (BTreeMap<_, _>, BTreeMap<_, _>) =
                mem::take(&mut state.completed)
                    .into_iter()
                    .partition(|(_, download)| download.status == Status::Error);
            state.completed = completed;
            failed
        };
        self.add_all(
            failed
                .into_iter()
                .map(|(id, entry)| {
                    let _ = self.sender.send(Event::Retried { id });
                    entry
                })
                .collect(),
            true,
        )
        .await
    }

    fn send_progress(&self, id: u32, progress: Progress) {
        if self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .downloading
            .contains_key(&id)
        {
            let _ = self.sender.send(Event::ProgressChanged { id, progress });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_options(
        &self,
        aria2_options: aria2::Options,
        discovery_options: discovery::Options,
        download_options: Options,
        extractor_options: extractor::Options,
        history_options: history::Options,
        postprocessing_options: postprocessing::Options,
        translation_options: translation::Options,
    ) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.aria2_options = aria2_options;
        state.discovery_options = discovery_options;
        state.download_options = download_options;
        state.extractor_options = extractor_options;
        state.history_options = history_options;
        state.postprocessing_options = postprocessing_options;
        state.translator.set_options(&translation_options);
    }

    fn start(&self, id: u32) {
        let manager = self.clone();
        tokio::spawn(async move {
            let log = Arc::new(Mutex::new(String::new()));
            let (options, file_type, path, exists_message, remove_source_data, starting_message) = {
                let state = manager.state.lock().unwrap_or_else(PoisonError::into_inner);
                let Some(entry) = state.downloading.get(&id) else {
                    return;
                };
                let file_type = entry.file_type();
                let discovery = &state.discovery_options;
                let extractor = &state.extractor_options;
                let postprocessing = &state.postprocessing_options;
                let aria2 = &state.aria2_options;
                let is_youtube = Url::parse(entry.url())
                    .is_ok_and(|url| url.host_str().is_some_and(|host| host.contains("youtube")));
                let avoid_opus = cfg!(windows)
                    && is_youtube
                    && discovery.preferred_audio_codec() == audio::Codec::Any
                    && file_type != file::Type::Webm;
                let has_audio_format = entry
                    .audio_format()
                    .is_some_and(|format| format.id() != "NONE_AUDIO");
                let _ = fs::create_dir_all(entry.save_folder());
                let mut options = ytdlp::Options::new(
                    entry.url(),
                    Some(Box::new({
                        let manager = manager.clone();
                        let log = log.clone();
                        let skip = AtomicU32::new(0);
                        move |line: &str| {
                            if skip.load(atomic::Ordering::Relaxed) > 0 {
                                skip.fetch_sub(1, atomic::Ordering::Relaxed);
                                return;
                            }
                            if line.trim().is_empty() {
                                return;
                            }
                            if line.starts_with(" ***") {
                                skip.store(4, atomic::Ordering::Relaxed);
                                return;
                            }
                            log.lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .push_str(&format!("{line}\n"));
                            let (value, speed, eta) = if line.starts_with("[Parabolic] Progress") {
                                match line.split(';').collect::<Vec<_>>().as_slice() {
                                    [_, status, downloaded, total, estimate, speed, eta]
                                        if !matches!(*status, "NA" | "finished" | "processing") =>
                                    {
                                        (
                                            downloaded.parse().unwrap_or(0.0)
                                                / total
                                                    .parse::<f64>()
                                                    .or_else(|_| estimate.parse())
                                                    .unwrap_or(1.0),
                                            speed.parse().unwrap_or(0.0),
                                            eta.parse::<f64>().map_or(-1, |eta| eta as i32),
                                        )
                                    }
                                    _ => (f64::NAN, 0.0, 0),
                                }
                            } else if line.starts_with("[#") {
                                line.rsplit('\r')
                                    .find_map(|candidate| {
                                        let bytes = |size: &str| {
                                            [
                                                ("GiB", 1024f64.powi(3)),
                                                ("MiB", 1024f64.powi(2)),
                                                ("KiB", 1024.0),
                                                ("B", 1.0),
                                            ]
                                            .into_iter()
                                            .find_map(|(unit, multiplier)| {
                                                size.find(unit).map(|index| {
                                                    size[..index].parse::<f64>().unwrap_or(0.0)
                                                        * multiplier
                                                })
                                            })
                                            .unwrap_or(0.0)
                                        };
                                        let [_, size, _, speed, eta] =
                                            candidate.split_whitespace().collect::<Vec<_>>()[..]
                                        else {
                                            return None;
                                        };
                                        let (downloaded, total) = size.split_once('/').filter(
                                            |(downloaded, total)| {
                                                !downloaded.is_empty() && !total.is_empty()
                                            },
                                        )?;
                                        Some((
                                            bytes(downloaded) / bytes(total),
                                            speed.get(3..).map_or(0.0, bytes),
                                            eta.get(4..eta.len().saturating_sub(1))
                                                .filter(|_| eta.len() > 5)
                                                .map_or(0, |eta| {
                                                    eta.chars()
                                                        .fold((0, 0), |(total, value), c| match c {
                                                            'h' => (total + value * 3600, 0),
                                                            'm' => (total + value * 60, 0),
                                                            's' => (total + value, 0),
                                                            _ => (
                                                                total,
                                                                value * 10
                                                                    + c.to_digit(10)
                                                                        .map_or(0, |digit| {
                                                                            digit as i32
                                                                        }),
                                                            ),
                                                        })
                                                        .0
                                                }),
                                        ))
                                    })
                                    .unwrap_or((f64::NAN, 0.0, 0))
                            } else if let Some(rest) = line.strip_prefix("[download] Sleeping ") {
                                match rest
                                    .split_once(" second")
                                    .and_then(|(seconds, _)| seconds.parse::<f64>().ok())
                                {
                                    Some(seconds) => {
                                        let manager = manager.clone();
                                        tokio::spawn(async move {
                                            let mut remaining = seconds;
                                            while remaining >= 1.0 {
                                                manager.send_progress(
                                                    id,
                                                    Progress {
                                                        eta: 0,
                                                        log: String::new(),
                                                        speed: remaining.floor(),
                                                        value: f64::NEG_INFINITY,
                                                    },
                                                );
                                                remaining -= 1.0;
                                                time::sleep(Duration::from_secs(1)).await;
                                            }
                                            manager.send_progress(
                                                id,
                                                Progress {
                                                    eta: 0,
                                                    log: String::new(),
                                                    speed: 0.0,
                                                    value: f64::NAN,
                                                },
                                            );
                                        });
                                        (f64::NEG_INFINITY, seconds, 0)
                                    }
                                    None => (f64::NEG_INFINITY, 0.0, 0),
                                }
                            } else {
                                (f64::NAN, 0.0, 0)
                            };
                            manager.send_progress(
                                id,
                                Progress {
                                    eta,
                                    log: line.to_owned(),
                                    speed,
                                    value,
                                },
                            );
                        }
                    })),
                    entry.cancellation_token.clone(),
                );
                options.add_arguments([
                    "--verbose",
                    "--progress",
                    "--newline",
                    "--progress-template",
                    "[Parabolic] Progress;%(progress.status)s;%(progress.downloaded_bytes)s;%(progress.total_bytes)s;%(progress.total_bytes_estimate)s;%(progress.speed)s;%(progress.eta)s",
                    "--progress-delta",
                    ".75",
                    "-t",
                    "sleep",
                    "--no-mtime",
                    "--no-embed-info-json",
                ]);
                options.add_arguments([
                    OsString::from("--paths"),
                    entry.save_folder().into(),
                    "--paths".into(),
                    OsString::from_iter([OsStr::new("temp:"), entry.save_folder().as_os_str()]),
                ]);
                options.add_arguments([
                    "--output".to_owned(),
                    format!("{}.%(ext)s", entry.save_filename()),
                    "--output".to_owned(),
                    format!(
                        "chapter:%(section_number)03d - {}.%(ext)s",
                        entry.save_filename()
                    ),
                    "--print".to_owned(),
                    "after_move:filepath".to_owned(),
                ]);
                if entry.requires_playlist_items()
                    && let Some(position) = entry.playlist_position()
                {
                    options.add_arguments(["--playlist-items".to_owned(), position.to_string()]);
                }
                if discovery.preferred_subtitle_format() == subtitle::Type::Srt
                    && options
                        .arguments()
                        .iter()
                        .any(|argument| argument == "--plugin-dir")
                {
                    options.add_arguments(["--use-postprocessor", "srt_fix"]);
                }
                options.add_argument(
                    if state.download_options.overwrite_existing_files()
                        && !fs::read_dir(entry.save_folder()).is_ok_and(|files| {
                            files.flatten().any(|file| {
                                file.file_name()
                                    .to_str()
                                    .and_then(|name| name.strip_prefix(entry.save_filename()))
                                    .is_some_and(|rest| {
                                        rest.contains(".part")
                                            || [".vtt", ".srt", ".ass", ".lrc"]
                                                .iter()
                                                .any(|extension| rest.ends_with(extension))
                                    })
                            })
                        })
                    {
                        "--force-overwrites"
                    } else {
                        "--no-force-overwrites"
                    },
                );
                if discovery.limit_characters() {
                    options.add_argument("--windows-filenames");
                }
                let format_sort = [
                    match discovery.preferred_video_codec() {
                        video::Codec::Any => None,
                        video::Codec::Av01 => Some("+vcodec:av01,res"),
                        video::Codec::H264 => Some("+vcodec:h264,res"),
                        video::Codec::H265 => Some("+vcodec:h265,res"),
                        video::Codec::Vp9 => Some("+vcodec:vp9,res"),
                    },
                    match discovery.preferred_audio_codec() {
                        audio::Codec::Aac => Some("+acodec:aac,quality"),
                        audio::Codec::Any => None,
                        audio::Codec::Flac => Some("+acodec:flac,quality"),
                        audio::Codec::Mp3 => Some("+acodec:mp3,quality"),
                        audio::Codec::Mp4a => Some("+acodec:mp4a,quality"),
                        audio::Codec::Opus => Some("+acodec:opus,quality"),
                        audio::Codec::Wav => Some("+acodec:wav,quality"),
                    },
                    match discovery.preferred_frame_rate() {
                        video::FrameRate::Any => None,
                        video::FrameRate::Fps24 => Some("+fps:24"),
                        video::FrameRate::Fps30 => Some("+fps:30"),
                        video::FrameRate::Fps60 => Some("+fps:60"),
                    },
                    (file_type.should_recode()
                        && discovery.preferred_video_codec() == video::Codec::Any)
                        .then_some(if file_type == file::Type::Webm {
                            "+vcodec:vp9"
                        } else {
                            "+vcodec:h264"
                        }),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(",");
                if !format_sort.is_empty() {
                    options.add_arguments(["--format-sort".to_owned(), format_sort]);
                }
                if !extractor.use_part_files() {
                    options.add_argument("--no-part");
                }
                if extractor.youtube_sponsor_block() {
                    options.add_arguments(["--sponsorblock-remove", "default"]);
                }
                if let Some(speed_limit) = extractor.speed_limit() {
                    options.add_arguments(["--limit-rate".to_owned(), format!("{speed_limit}K")]);
                }
                if !extractor.proxy_url().is_empty() {
                    options.add_argument("--proxy");
                    options.add_argument(extractor.proxy_url());
                }
                if extractor.cookies_browser() != cookies::Browser::None {
                    options.add_argument("--cookies-from-browser");
                    options.add_argument(extractor.cookies_browser().to_argument_string());
                } else if extractor.cookies_path().exists() {
                    options.add_argument("--cookies");
                    options.add_argument(extractor.cookies_path());
                }
                if extractor.translate_metadata_and_chapters()
                    && let Some(language) = [
                        state.translator.language().replace('_', "-"),
                        sys_locale::get_locale().unwrap_or_default(),
                    ]
                    .into_iter()
                    .find(|language| translation::is_youtube_supported_language(language))
                {
                    options.add_arguments([
                        "--extractor-args".to_owned(),
                        format!("youtube:lang={language}"),
                    ]);
                }
                if postprocessing.embed_metadata() {
                    options.add_argument("--embed-metadata");
                    if let Some(position) = entry.playlist_position() {
                        options.add_arguments([
                            "--postprocessor-args".to_owned(),
                            format!("Metadata+ffmpeg:-metadata track={position}"),
                        ]);
                    }
                }
                if postprocessing.embed_thumbnails() {
                    options.add_arguments([
                        if file_type.supports_thumbnails() {
                            "--embed-thumbnail"
                        } else {
                            "--write-thumbnail"
                        },
                        "--convert-thumbnails",
                        "jpg",
                    ]);
                    if postprocessing.crop_audio_thumbnails() && file_type.is_audio() {
                        options.add_arguments([
                            "--exec".to_owned(),
                            format!(
                                "before_dl:\"{}\" -i %(thumbnails.-1.filepath)q -vf crop=\"'if(gt(ih,iw),iw,ih)':'if(gt(iw,ih),ih,iw)'\" %(thumbnails.-1.filepath)q.tmp.jpg",
                                ffmpeg::executable_path().display()
                            ),
                            "--exec".to_owned(),
                            if cfg!(windows) {
                                "before_dl:del %(thumbnails.-1.filepath)q"
                            } else {
                                "before_dl:rm %(thumbnails.-1.filepath)q"
                            }
                            .to_owned(),
                            "--exec".to_owned(),
                            if cfg!(windows) {
                                "before_dl:move %(thumbnails.-1.filepath)q.tmp.jpg %(thumbnails.-1.filepath)q"
                            } else {
                                "before_dl:mv %(thumbnails.-1.filepath)q.tmp.jpg %(thumbnails.-1.filepath)q"
                            }
                            .to_owned(),
                        ]);
                    }
                }
                if postprocessing.embed_chapters() {
                    options.add_argument("--embed-chapters");
                }
                if aria2.use_aria() {
                    options.add_arguments([
                        OsString::from("--downloader"),
                        aria2::executable_path().into(),
                        "--downloader-args".into(),
                        format!(
                            "aria2c:--summary-interval={} --enable-color=false -x {} -k {}M",
                            if cfg!(windows) { 0 } else { 1 },
                            aria2.max_connections_per_server(),
                            aria2.min_split_size()
                        )
                        .into(),
                        "--concurrent-fragments".into(),
                        "8".into(),
                    ]);
                }
                options.add_credential(entry.credential());
                if file_type.is_audio() {
                    options.add_arguments(["--extract-audio", "--audio-quality", "0"]);
                    if !file_type.is_generic() {
                        options.add_arguments([
                            "--audio-format",
                            if file_type == file::Type::Ogg {
                                "vorbis"
                            } else {
                                file_type.dot_extension().trim_start_matches('.')
                            },
                        ]);
                    }
                } else if file_type.is_video() && !file_type.is_generic() {
                    options.add_arguments([
                        "--remux-video",
                        file_type.dot_extension().trim_start_matches('.'),
                    ]);
                    if file_type.should_recode() {
                        options.add_arguments([
                            "--recode-video",
                            file_type.dot_extension().trim_start_matches('.'),
                        ]);
                    }
                }
                let best_audio = if avoid_opus {
                    "(bestaudio[acodec!=opus]/bestaudio)"
                } else {
                    "bestaudio"
                };
                let audio_selector = match entry.audio_bitrate() {
                    Some(bitrate) if bitrate == f64::MAX => best_audio.to_owned(),
                    Some(-1.0) => "worstaudio".to_owned(),
                    Some(bitrate) => {
                        let no_opus = if avoid_opus { "[acodec!=opus]" } else { "" };
                        format!(
                            "(bestaudio[abr={bitrate}]{no_opus}/bestaudio[abr<={bitrate}]{no_opus}/bestaudio)"
                        )
                    }
                    None => match entry.audio_format().map(file::Format::id) {
                        None | Some("NONE_AUDIO") => String::new(),
                        Some("BEST_AUDIO") => best_audio.to_owned(),
                        Some("WORST_AUDIO") => "worstaudio".to_owned(),
                        Some(id) => id.to_owned(),
                    },
                };
                let mut audio_handled = false;
                let mut selector = match entry
                    .video_format()
                    .filter(|format| format.id() != "NONE_VIDEO")
                {
                    Some(format) if !file_type.is_audio() => match format.id() {
                        "BEST_VIDEO" => "bestvideo*".to_owned(),
                        "WORST_VIDEO" => "worstvideo*".to_owned(),
                        id => id.to_owned(),
                    },
                    Some(format) => {
                        if (format.kind() == file::Kind::Audio
                            || format.bitrate().is_some()
                            || format.audio_language().is_some()
                            || format.audio_codec().is_some())
                            && !has_audio_format
                        {
                            format.id().to_owned()
                        } else {
                            String::new()
                        }
                    }
                    None => match entry.video_resolution().filter(|_| !file_type.is_audio()) {
                        Some(resolution) => {
                            let audio = if audio_selector.is_empty() {
                                String::new()
                            } else {
                                format!("+{audio_selector}")
                            };
                            audio_handled = !audio_selector.is_empty();
                            if *resolution == video::Resolution::best() {
                                format!("bestvideo*{audio}")
                            } else if *resolution == video::Resolution::worst() {
                                format!("worstvideo*{audio}")
                            } else {
                                format!(
                                    "bestvideo*[height={0}]{1}/bestvideo*[width={0}]{1}/bestvideo*[height<={0}]{1}/bestvideo*[width<={0}]{1}/bestvideo*{1}",
                                    resolution.height(),
                                    audio
                                )
                            }
                        }
                        None => String::new(),
                    },
                };
                if !audio_handled && !audio_selector.is_empty() {
                    selector = if !selector.is_empty() {
                        format!("{selector}+{audio_selector}")
                    } else if file_type.is_video() && has_audio_format {
                        format!(
                            "{}+{audio_selector}",
                            if entry.audio_format().map(file::Format::id) == Some("WORST_AUDIO") {
                                "worstvideo*"
                            } else {
                                "bestvideo*"
                            }
                        )
                    } else {
                        audio_selector
                    };
                }
                if !selector.is_empty() {
                    if selector
                        .rsplit('/')
                        .next()
                        .is_some_and(|fallback| fallback.contains('+'))
                    {
                        selector.push_str(if selector.starts_with("worst") {
                            "/worst"
                        } else {
                            "/best"
                        });
                    }
                    options.add_arguments(["--format".to_owned(), selector]);
                }
                if !entry.subtitle_languages().is_empty() {
                    options.add_arguments([
                        "--sub-langs".to_owned(),
                        entry
                            .subtitle_languages()
                            .iter()
                            .map(|language| format!("{},", language.language()))
                            .chain(["-live_chat".to_owned()])
                            .collect(),
                    ]);
                    if is_youtube {
                        options.add_arguments(["--sleep-subtitles", "30"]);
                    }
                    options.add_argument("--write-subs");
                    if discovery.include_auto_generated_subtitles() {
                        options.add_argument("--write-auto-subs");
                    }
                    options.add_arguments(match discovery.preferred_subtitle_format() {
                        subtitle::Type::Any | subtitle::Type::Vtt => {
                            ["--sub-format", "vtt/best", "--convert-subs", "vtt"]
                        }
                        subtitle::Type::Ass => {
                            ["--sub-format", "ass/best", "--convert-subs", "ass"]
                        }
                        subtitle::Type::Lrc => {
                            ["--sub-format", "lrc/best", "--convert-subs", "lrc"]
                        }
                        subtitle::Type::Srt => {
                            ["--sub-format", "srt/best", "--convert-subs", "srt"]
                        }
                    });
                    if postprocessing.embed_subtitles()
                        && file_type.supports_subtitle(&discovery.preferred_subtitle_format())
                    {
                        options.add_arguments(["--embed-subs", "--compat-options", "no-keep-subs"]);
                    }
                }
                if entry.split_chapters() {
                    options.add_arguments([
                        "--split-chapters".to_owned(),
                        "--postprocessor-args".to_owned(),
                        format!(
                            "SplitChapters:-map_metadata 0 -map_chapters -1{}",
                            if file_type == file::Type::Flac {
                                " -c:a flac"
                            } else {
                                ""
                            }
                        ),
                    ]);
                }
                if entry.export_description() {
                    options.add_argument("--write-description");
                }
                options.add_arguments([
                    "--postprocessor-args".to_owned(),
                    match entry.postprocessing_argument() {
                        Some(argument)
                            if argument.executable() == postprocessing::Executable::FFmpeg
                                && argument.step() == postprocessing::Step::None =>
                        {
                            format!(
                                "{} -threads {}",
                                argument.to_argument_string(),
                                postprocessing.threads()
                            )
                        }
                        Some(argument) => argument.to_argument_string(),
                        None => format!("ffmpeg:-threads {}", postprocessing.threads()),
                    },
                ]);
                if let Some(time_frame) = entry.time_frame() {
                    options.add_arguments([
                        "--postprocessor-args".to_owned(),
                        format!(
                            "Merger+ffmpeg_i:-ss {} -t {}",
                            time_frame.start().as_secs(),
                            time_frame
                                .end()
                                .saturating_sub(time_frame.start())
                                .as_secs()
                        ),
                    ]);
                }
                options.add_user_arguments(state.download_options.ytdlp_arguments());
                (
                    options,
                    file_type,
                    entry.path.clone(),
                    (entry.path.exists() && !state.download_options.overwrite_existing_files())
                        .then(|| {
                            state
                                .translator
                                ._g("The file already exists and overwriting is disabled.")
                                .to_owned()
                        }),
                    postprocessing.remove_source_data(),
                    state.translator._g("Starting download...").to_owned(),
                )
            };
            let (status, show_notification, final_path) = if let Some(message) = exists_message {
                log.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push_str(&format!("{message}\n"));
                manager.send_progress(
                    id,
                    Progress {
                        eta: 0,
                        log: message,
                        speed: 0.0,
                        value: f64::NAN,
                    },
                );
                (Status::Error, false, path)
            } else {
                manager.send_progress(
                    id,
                    Progress {
                        eta: 0,
                        log: starting_message,
                        speed: 0.0,
                        value: f64::NAN,
                    },
                );
                match ytdlp::execute(&options).await {
                    Ok(output) => {
                        let final_path = output
                            .lines()
                            .rev()
                            .map(str::trim)
                            .find(|line| !line.is_empty())
                            .map(PathBuf::from)
                            .filter(|path| path.exists())
                            .unwrap_or(path);
                        if remove_source_data {
                            let _ = task::spawn_blocking({
                                let path = final_path.clone();
                                move || {
                                    let strip_id3v2 = |tag: &mut Id3v2Tag| {
                                        for id in ["COMM", "TENC", "TSSE", "WXXX"] {
                                            if let Ok(id) = FrameId::new(id) {
                                                tag.remove(&id).count();
                                            }
                                        }
                                        for description in [
                                            "comment",
                                            "COMMENT",
                                            "description",
                                            "DESCRIPTION",
                                            "purl",
                                            "PURL",
                                            "synopsis",
                                            "SYNOPSIS",
                                            "url",
                                            "URL",
                                        ] {
                                            tag.remove_user_text(description);
                                        }
                                    };
                                    let strip_vorbis_comments = |tag: &mut VorbisComments| {
                                        for (key, value) in tag
                                            .take_items()
                                            .filter(|(key, _)| {
                                                ![
                                                    "comment",
                                                    "description",
                                                    "encoded-by",
                                                    "encodedby",
                                                    "encoder",
                                                    "purl",
                                                    "synopsis",
                                                    "url",
                                                ]
                                                .iter()
                                                .any(|removed| key.eq_ignore_ascii_case(removed))
                                            })
                                            .collect::<Vec<_>>()
                                        {
                                            tag.push(key, value);
                                        }
                                    };
                                    match file_type {
                                        file::Type::AudioGeneric
                                        | file::Type::Avi
                                        | file::Type::Mkv
                                        | file::Type::VideoGeneric
                                        | file::Type::Webm => {}
                                        file::Type::Flac => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    FlacFile::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                if let Some(tag) = media.vorbis_comments_mut() {
                                                    strip_vorbis_comments(tag);
                                                }
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                        file::Type::M4a | file::Type::Mov | file::Type::Mp4 => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    Mp4File::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                if let Some(ilst) = media.ilst_mut() {
                                                    for ident in [
                                                        *b"\xa9cmt",
                                                        *b"\xa9enc",
                                                        *b"\xa9too",
                                                        *b"desc",
                                                        *b"ldes",
                                                        *b"purl",
                                                    ] {
                                                        ilst.remove(&AtomIdent::Fourcc(ident))
                                                            .count();
                                                    }
                                                }
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                        file::Type::Mp3 => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    MpegFile::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                if let Some(tag) = media.id3v2_mut() {
                                                    strip_id3v2(tag);
                                                }
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                        file::Type::Ogg => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    VorbisFile::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                strip_vorbis_comments(media.vorbis_comments_mut());
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                        file::Type::Opus => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    OpusFile::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                strip_vorbis_comments(media.vorbis_comments_mut());
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                        file::Type::Wav => {
                                            if let Some(mut media) =
                                                fs::File::open(&path).ok().and_then(|mut handle| {
                                                    WavFile::read_from(
                                                        &mut handle,
                                                        ParseOptions::new(),
                                                    )
                                                    .ok()
                                                })
                                            {
                                                if let Some(tag) = media.id3v2_mut() {
                                                    strip_id3v2(tag);
                                                }
                                                let _ = media
                                                    .save_to_path(&path, WriteOptions::default());
                                            }
                                        }
                                    }
                                }
                            })
                            .await;
                        }
                        (Status::Success, true, final_path)
                    }
                    Err(ytdlp::Error::Cancelled) => (Status::Stopped, true, path),
                    Err(_) => (Status::Error, true, path),
                }
            };
            let next = {
                let mut state = manager.state.lock().unwrap_or_else(PoisonError::into_inner);
                let Some(mut download) = state.downloading.remove(&id) else {
                    return;
                };
                download.path = final_path.clone();
                download.status = status;
                state.completed.insert(id, download);
                if state.downloading.len()
                    < usize::try_from(state.download_options.max_number_of_active_downloads())
                        .unwrap_or(1)
                    && let Some((next, mut download)) = state.queued.pop_first()
                {
                    download.status = Status::Running;
                    state.downloading.insert(next, download);
                    Some(next)
                } else {
                    None
                }
            };
            if let Ok(store) = recovery::Store::new().await {
                let _ = store.remove(id).await;
            }
            let _ = manager.sender.send(Event::Completed {
                id,
                log: log.lock().unwrap_or_else(PoisonError::into_inner).clone(),
                path: final_path,
                show_notification,
                status,
            });
            if let Some(next) = next {
                let _ = manager.sender.send(Event::StartedFromQueue { id: next });
                manager.start(next);
            }
        });
    }

    pub async fn stop(&self, id: u32) -> Result<bool, Error> {
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(mut download) = state
                .downloading
                .remove(&id)
                .or_else(|| state.queued.remove(&id))
            else {
                return Ok(false);
            };
            download.cancellation_token.cancel();
            download.status = Status::Stopped;
            state.completed.insert(id, download);
        }
        recovery::Store::new().await?.remove(id).await?;
        let _ = self.sender.send(Event::Stopped { id });
        Ok(true)
    }

    pub async fn stop_all(&self) -> Result<(), Error> {
        let ids = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            mem::take(&mut state.downloading)
                .into_iter()
                .chain(mem::take(&mut state.queued))
                .map(|(id, mut download)| {
                    download.cancellation_token.cancel();
                    download.status = Status::Stopped;
                    state.completed.insert(id, download);
                    let _ = self.sender.send(Event::Stopped { id });
                    id
                })
                .collect::<Vec<_>>()
        };
        recovery::Store::new().await?.remove_all(&ids).await?;
        Ok(())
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

impl Progress {
    pub fn eta(&self) -> i32 {
        self.eta
    }

    pub fn eta_string(&self) -> String {
        if self.eta < 0 {
            String::new()
        } else if self.eta >= 3600 {
            format!(
                "{}:{:02}:{:02}",
                self.eta / 3600,
                self.eta / 60 % 60,
                self.eta % 60
            )
        } else {
            format!("{}:{:02}", self.eta / 60, self.eta % 60)
        }
    }

    pub fn log(&self) -> &str {
        &self.log
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn speed_string(&self) -> String {
        let (speed, unit) = ["KB/s", "MB/s", "GB/s"].into_iter().fold(
            (self.speed, "B/s"),
            |(speed, unit), next| {
                if speed >= 1024.0 {
                    (speed / 1024.0, next)
                } else {
                    (speed, unit)
                }
            },
        );
        format!("{speed:.2} {unit}")
    }

    pub fn value(&self) -> f64 {
        self.value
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
