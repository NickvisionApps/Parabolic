use crate::{
    audio, batch,
    config::{self, Configure},
    cookies, file, keyring, network, process, subtitle, video, ytdlp,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    ops,
    path::{Path, PathBuf},
    slice,
    sync::atomic::{self, AtomicU32, AtomicUsize},
    time::Duration,
};
use url::Url;

pub type ProgressCallback = dyn Fn(&Progress) + Sync;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("{0}")]
    Failed(String),
    #[error("yt-dlp did not return a valid json")]
    InvalidOutput,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Network(#[from] network::Error),
    #[error("no urls were found in the batch file")]
    NoUrls,
    #[error(transparent)]
    Process(#[from] process::Error),
}

#[derive(Debug)]
pub struct Entry {
    formats: Vec<file::Format>,
    kind: file::Kind,
    playlist_index: Option<u64>,
    requires_playlist_items_option: bool,
    subtitle_languages: Vec<subtitle::Language>,
    suggested_save_folder: PathBuf,
    thumbnail_url: String,
    time_frame: file::TimeFrame,
    title: String,
    url: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    flatten_playlists: bool,
    include_auto_generated_subtitles: bool,
    include_media_id_in_title: bool,
    include_super_resolutions: bool,
    limit_characters: bool,
    preferred_audio_codec: audio::Codec,
    preferred_frame_rate: video::FrameRate,
    preferred_subtitle_format: subtitle::Type,
    preferred_video_codec: video::Codec,
    use_dearrow: bool,
    ytdlp_arguments: String,
}

#[derive(Debug)]
pub struct Progress {
    completed: usize,
    log: String,
    total: usize,
}

#[derive(Debug)]
pub struct Result {
    entries: Vec<Entry>,
    has_suggested_save_folder: bool,
    id: u32,
    title: String,
    url: String,
}

impl Entry {
    pub fn new(
        json: &Value,
        options: &Options,
        suggested_save_folder: impl Into<PathBuf>,
        suggested_filename: impl Into<String>,
    ) -> Self {
        let playlist_index = json["playlist_index"].as_u64();
        let url = json["url"].as_str().unwrap_or_default();
        let webpage_url = json["webpage_url"].as_str().unwrap_or_default();
        let mut title: String = suggested_filename.into();
        if title.is_empty() {
            title = json["title"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| {
                    Url::parse(url).ok().and_then(|parsed| {
                        parsed.path_segments().and_then(|mut segments| {
                            segments
                                .rfind(|segment| !segment.is_empty())
                                .map(str::to_owned)
                        })
                    })
                })
                .unwrap_or_default();
        }
        if options.include_media_id_in_title()
            && let Some(id) = json["display_id"]
                .as_str()
                .or_else(|| {
                    json["id"].as_str().filter(|_| {
                        json["_type"]
                            .as_str()
                            .is_some_and(|kind| kind.starts_with("url"))
                    })
                })
                .filter(|id| !id.is_empty())
        {
            title += &format!(" [{id}]");
        }
        let mut has_audio_formats = false;
        let mut has_video_formats = false;
        let mut formats = Vec::new();
        let mut skipped_formats = Vec::new();
        for format in json["formats"]
            .as_array()
            .into_iter()
            .flatten()
            .map(file::Format::from_ytdlp_json)
        {
            if format.kind() == file::Kind::Image
                || (!options.include_super_resolutions()
                    && format.id().to_ascii_lowercase().ends_with("-sr"))
            {
                continue;
            }
            match format.kind() {
                file::Kind::Audio => has_audio_formats = true,
                file::Kind::Video => has_video_formats = true,
                _ => {}
            }
            if format.has_preferred_video_codec(options.preferred_video_codec())
                && format.has_preferred_audio_codec(options.preferred_audio_codec())
                && format.has_preferred_frame_rate(options.preferred_frame_rate())
            {
                formats.push(format);
            } else {
                skipped_formats.push(format);
            }
        }
        if formats.is_empty() && !skipped_formats.is_empty() {
            let preferred_codec_formats: Vec<file::Format> = skipped_formats
                .iter()
                .filter(|format| {
                    format.has_preferred_video_codec(options.preferred_video_codec())
                        && format.has_preferred_audio_codec(options.preferred_audio_codec())
                })
                .cloned()
                .collect();
            formats = if preferred_codec_formats.is_empty() {
                skipped_formats
            } else {
                preferred_codec_formats
            };
        } else if let Some(kind) = [file::Kind::Video, file::Kind::Audio]
            .into_iter()
            .find(|kind| {
                !formats.iter().any(|format| {
                    format.kind() == *kind
                        && *format != file::Format::none_video()
                        && *format != file::Format::none_audio()
                }) && skipped_formats.iter().any(|format| format.kind() == *kind)
            })
        {
            let preferred_codec_formats: Vec<file::Format> = skipped_formats
                .iter()
                .filter(|format| {
                    format.kind() == kind
                        && if kind == file::Kind::Video {
                            format.has_preferred_video_codec(options.preferred_video_codec())
                        } else {
                            format.has_preferred_audio_codec(options.preferred_audio_codec())
                        }
                })
                .cloned()
                .collect();
            if preferred_codec_formats.is_empty() {
                formats.extend(
                    skipped_formats
                        .into_iter()
                        .filter(|format| format.kind() == kind),
                );
            } else {
                formats.extend(preferred_codec_formats);
            }
        }
        formats.sort();
        formats.extend([file::Format::none_audio(), file::Format::none_video()]);
        if has_video_formats || !has_audio_formats {
            formats.extend([file::Format::best_video(), file::Format::worst_video()]);
        }
        if has_audio_formats || !has_video_formats {
            formats.extend([file::Format::best_audio(), file::Format::worst_audio()]);
        }
        let mut subtitle_languages: Vec<subtitle::Language> = json["automatic_captions"]
            .as_object()
            .filter(|_| options.include_auto_generated_subtitles())
            .into_iter()
            .flat_map(|captions| {
                captions
                    .keys()
                    .map(|language| subtitle::Language::new(language, true))
            })
            .chain(
                json["subtitles"]
                    .as_object()
                    .into_iter()
                    .flat_map(|subtitles| {
                        subtitles
                            .keys()
                            .filter(|language| *language != "live_chat")
                            .map(|language| subtitle::Language::new(language, false))
                    }),
            )
            .collect();
        subtitle_languages.sort();
        Self {
            formats,
            kind: if has_audio_formats && !has_video_formats {
                file::Kind::Audio
            } else {
                file::Kind::Video
            },
            playlist_index,
            requires_playlist_items_option: false,
            subtitle_languages,
            suggested_save_folder: suggested_save_folder.into(),
            thumbnail_url: json["thumbnail"]
                .as_str()
                .or_else(|| {
                    json["thumbnails"]
                        .as_array()
                        .and_then(|thumbnails| thumbnails.last())
                        .and_then(|thumbnail| thumbnail["url"].as_str())
                })
                .filter(|thumbnail| Url::parse(thumbnail).is_ok())
                .unwrap_or_default()
                .to_owned(),
            time_frame: json["duration"]
                .as_f64()
                .map(|duration| {
                    file::TimeFrame::new(Duration::ZERO, Duration::from_secs(duration as u64))
                })
                .unwrap_or_default(),
            title: title
                .chars()
                .map(|c| {
                    if c == '\0'
                        || c == '/'
                        || ((cfg!(windows) || options.limit_characters())
                            && (c < ' ' || "<>:\"\\|?*".contains(c)))
                    {
                        '_'
                    } else {
                        c
                    }
                })
                .collect(),
            url: if Url::parse(webpage_url).is_ok() {
                webpage_url
            } else if Url::parse(url).is_ok()
                && (playlist_index.is_none()
                    || ![".m3u8", ".mpd", ".f4m", ".ism"]
                        .iter()
                        .any(|manifest| url.contains(manifest)))
            {
                url
            } else {
                ""
            }
            .to_owned(),
        }
    }

    pub fn formats(&self) -> &[file::Format] {
        &self.formats
    }

    pub fn kind(&self) -> file::Kind {
        self.kind
    }

    pub fn playlist_index(&self) -> Option<u64> {
        self.playlist_index
    }

    pub fn requires_playlist_items_option(&self) -> bool {
        self.requires_playlist_items_option
    }

    fn set_requires_playlist_items_option(&mut self, value: bool) {
        self.requires_playlist_items_option = value;
    }

    pub fn subtitle_languages(&self) -> &[subtitle::Language] {
        &self.subtitle_languages
    }

    pub fn suggested_save_folder(&self) -> &Path {
        &self.suggested_save_folder
    }

    pub fn thumbnail_url(&self) -> &str {
        &self.thumbnail_url
    }

    pub fn time_frame(&self) -> &file::TimeFrame {
        &self.time_frame
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Eq for Entry {}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.url == other.url
    }
}

impl Options {
    pub fn flatten_playlists(&self) -> bool {
        self.flatten_playlists
    }

    pub fn set_flatten_playlists(&mut self, value: bool) {
        self.flatten_playlists = value;
    }

    pub fn include_auto_generated_subtitles(&self) -> bool {
        self.include_auto_generated_subtitles
    }

    pub fn set_include_auto_generated_subtitles(&mut self, value: bool) {
        self.include_auto_generated_subtitles = value;
    }

    pub fn include_media_id_in_title(&self) -> bool {
        self.include_media_id_in_title
    }

    pub fn set_include_media_id_in_title(&mut self, value: bool) {
        self.include_media_id_in_title = value;
    }

    pub fn include_super_resolutions(&self) -> bool {
        self.include_super_resolutions
    }

    pub fn set_include_super_resolutions(&mut self, value: bool) {
        self.include_super_resolutions = value;
    }

    pub fn limit_characters(&self) -> bool {
        self.limit_characters
    }

    pub fn set_limit_characters(&mut self, value: bool) {
        self.limit_characters = value;
    }

    pub fn preferred_audio_codec(&self) -> audio::Codec {
        self.preferred_audio_codec
    }

    pub fn set_preferred_audio_codec(&mut self, value: audio::Codec) {
        self.preferred_audio_codec = value;
    }

    pub fn preferred_frame_rate(&self) -> video::FrameRate {
        self.preferred_frame_rate
    }

    pub fn set_preferred_frame_rate(&mut self, value: video::FrameRate) {
        self.preferred_frame_rate = value;
    }

    pub fn preferred_subtitle_format(&self) -> subtitle::Type {
        self.preferred_subtitle_format
    }

    pub fn set_preferred_subtitle_format(&mut self, value: subtitle::Type) {
        self.preferred_subtitle_format = value;
    }

    pub fn preferred_video_codec(&self) -> video::Codec {
        self.preferred_video_codec
    }

    pub fn set_preferred_video_codec(&mut self, value: video::Codec) {
        self.preferred_video_codec = value;
    }

    pub fn use_dearrow(&self) -> bool {
        self.use_dearrow
    }

    pub fn set_use_dearrow(&mut self, value: bool) {
        self.use_dearrow = value;
    }

    pub fn ytdlp_arguments(&self) -> &str {
        &self.ytdlp_arguments
    }

    pub fn set_ytdlp_arguments(&mut self, value: impl Into<String>) {
        self.ytdlp_arguments = value.into();
    }
}

impl Configure for Options {
    const KEY: &str = "discovery_options";
}

impl Default for Options {
    fn default() -> Self {
        Self {
            flatten_playlists: false,
            include_auto_generated_subtitles: true,
            include_media_id_in_title: true,
            include_super_resolutions: true,
            limit_characters: cfg!(windows),
            preferred_audio_codec: audio::Codec::Any,
            preferred_frame_rate: video::FrameRate::Any,
            preferred_subtitle_format: subtitle::Type::Any,
            preferred_video_codec: video::Codec::Any,
            use_dearrow: false,
            ytdlp_arguments: String::new(),
        }
    }
}

impl Progress {
    pub fn new(log: impl Into<String>, completed: usize, total: usize) -> Self {
        Self {
            completed,
            log: log.into(),
            total,
        }
    }

    pub fn completed(&self) -> usize {
        self.completed
    }

    pub fn log(&self) -> &str {
        &self.log
    }

    pub fn total(&self) -> usize {
        self.total
    }
}

impl Result {
    pub fn new(url: impl Into<String>, title: impl Into<String>) -> Self {
        static NEXT_ID: AtomicU32 = AtomicU32::new(1);
        Self {
            entries: Vec::new(),
            has_suggested_save_folder: false,
            id: NEXT_ID.fetch_add(1, atomic::Ordering::Relaxed),
            title: title.into(),
            url: url.into(),
        }
    }

    pub fn from_results(
        url: impl Into<String>,
        title: impl Into<String>,
        results: Vec<Result>,
    ) -> Self {
        let mut result = Self::new(url, title);
        for other in results {
            result.has_suggested_save_folder |= other.has_suggested_save_folder;
            result.entries.extend(other.entries);
        }
        result
    }

    pub fn from_ytdlp_json(
        json: &Value,
        options: &Options,
        url: impl Into<String>,
        suggested_save_folder: &Path,
        suggested_filename: impl Into<String>,
    ) -> Self {
        let suggested_filename = suggested_filename.into();
        let mut result = Self::new(url, json["title"].as_str().unwrap_or(&suggested_filename));
        result.has_suggested_save_folder = !suggested_save_folder.as_os_str().is_empty();
        match json["entries"].as_array() {
            Some(entries) => {
                let mut pending: Vec<&Value> = entries.iter().rev().collect();
                while let Some(entry) = pending.pop() {
                    if let Some(entries) = entry["entries"].as_array() {
                        pending.extend(entries.iter().rev());
                    } else if entry.is_object() {
                        result
                            .entries
                            .push(Entry::new(entry, options, suggested_save_folder, ""));
                    }
                }
                let mut url_counts: HashMap<String, usize> = HashMap::new();
                for entry in result
                    .entries
                    .iter()
                    .filter(|entry| entry.playlist_index().is_some() && !entry.url().is_empty())
                {
                    *url_counts.entry(entry.url().to_owned()).or_default() += 1;
                }
                for entry in &mut result.entries {
                    entry.set_requires_playlist_items_option(
                        entry.playlist_index().is_some()
                            && url_counts.get(entry.url()).is_some_and(|count| *count > 1),
                    );
                }
            }
            None => result.entries.push(Entry::new(
                json,
                options,
                suggested_save_folder,
                suggested_filename,
            )),
        }
        result
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn has_suggested_save_folder(&self) -> bool {
        self.has_suggested_save_folder
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn is_playlist(&self) -> bool {
        self.entries.len() > 1
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn sort(&mut self) {
        self.entries.sort_by(|a, b| a.title().cmp(b.title()));
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

impl ops::Index<usize> for Result {
    type Output = Entry;

    fn index(&self, index: usize) -> &Self::Output {
        &self.entries[index]
    }
}

impl<'a> IntoIterator for &'a Result {
    type Item = &'a Entry;
    type IntoIter = slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

pub fn run_for_file(
    path: &Path,
    credential: Option<&keyring::Credential>,
    progress: &ProgressCallback,
    cancellation_token: &process::CancellationToken,
) -> std::result::Result<Result, Error> {
    let mut error = Error::NoUrls;
    let mut results = Vec::new();
    let items = batch::read_file(path);
    for (index, item) in items.iter().enumerate() {
        match run(
            item.url(),
            item.suggested_save_folder(),
            item.suggested_filename(),
            credential,
            &|line| progress(&Progress::new(line, index, items.len())),
            cancellation_token,
        ) {
            Ok(result) => results.push(result),
            Err(Error::Config(error)) => return Err(Error::Config(error)),
            Err(Error::Process(process::Error::Cancelled)) => break,
            Err(e) => error = e,
        }
        progress(&Progress::new("", index + 1, items.len()));
    }
    if cancellation_token.is_cancelled() {
        return Err(process::Error::Cancelled.into());
    }
    if results.is_empty() {
        return Err(error);
    }
    Ok(Result::from_results(
        path.to_string_lossy(),
        path.file_stem().unwrap_or_default().to_string_lossy(),
        results,
    ))
}

pub fn run_for_url(
    url: impl Into<String>,
    credential: Option<&keyring::Credential>,
    progress: &ProgressCallback,
    cancellation_token: &process::CancellationToken,
) -> std::result::Result<Result, Error> {
    let url: String = url.into();
    let completed = AtomicUsize::new(0);
    let total = AtomicUsize::new(1);
    let result = run(
        network::normalize_url(&url).unwrap_or(url),
        Path::new(""),
        "",
        credential,
        &|line| {
            if let Some((item, count)) = line
                .strip_prefix("[download] Downloading item ")
                .and_then(|rest| rest.split_once(" of "))
                .and_then(|(item, count)| Some((item.parse::<usize>().ok()?, count.parse().ok()?)))
            {
                completed.store(item.saturating_sub(1), atomic::Ordering::Relaxed);
                total.store(count, atomic::Ordering::Relaxed);
            }
            progress(&Progress::new(
                line,
                completed.load(atomic::Ordering::Relaxed),
                total.load(atomic::Ordering::Relaxed),
            ));
        },
        cancellation_token,
    )?;
    progress(&Progress::new(
        "",
        total.load(atomic::Ordering::Relaxed),
        total.load(atomic::Ordering::Relaxed),
    ));
    Ok(result)
}

fn run(
    url: impl Into<String>,
    suggested_save_folder: &Path,
    suggested_filename: &str,
    credential: Option<&keyring::Credential>,
    output_callback: &process::OutputCallback,
    cancellation_token: &process::CancellationToken,
) -> std::result::Result<Result, Error> {
    let url: String = url.into();
    let discovery_options = Options::load()?;
    let network_options = network::Options::load()?;
    let mut additional: Vec<OsString> = vec![
        "--paths".into(),
        OsString::from_iter([
            OsStr::new("temp:"),
            dirs::cache_dir().unwrap_or_default().as_os_str(),
        ]),
        "--dump-single-json".into(),
        "--no-quiet".into(),
        "--skip-download".into(),
        "--ignore-errors".into(),
    ];
    if discovery_options.limit_characters() {
        additional.push("--windows-filenames".into());
    }
    if discovery_options.flatten_playlists() {
        additional.push("--flat-playlist".into());
    }
    if discovery_options.use_dearrow() {
        additional.push("--use-postprocessor".into());
        additional.push("DeArrow:when=pre_process".into());
    }
    let proxy_url = network::proxy_url()?;
    if !proxy_url.is_empty() {
        additional.push("--proxy".into());
        additional.push(proxy_url.into());
    }
    if network_options.cookies_browser() != cookies::Browser::None {
        additional.push("--cookies-from-browser".into());
        additional.push(
            network_options
                .cookies_browser()
                .to_argument_string()
                .into(),
        );
    } else if network_options.cookies_path().is_file() {
        additional.push("--cookies".into());
        additional.push(network_options.cookies_path().into());
    }
    if network_options.has_cookies() {
        additional.push("--extractor-args".into());
        additional.push(ytdlp::YOUTUBE_COOKIES_PLAYER_CLIENTS.into());
    }
    let arguments = ytdlp::arguments(
        &url,
        credential,
        additional,
        discovery_options.ytdlp_arguments(),
    );
    let is_flat = arguments
        .iter()
        .rev()
        .find(|argument| {
            matches!(
                argument.to_str(),
                Some("--flat-playlist" | "--no-flat-playlist")
            )
        })
        .is_some_and(|argument| argument.to_str() == Some("--flat-playlist"));
    let output = process::run(
        ytdlp::executable_path(),
        arguments,
        Some(&|line| {
            if !line.starts_with('{') {
                output_callback(line);
            }
        }),
        cancellation_token,
    )?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let Some(line) = stdout.lines().rfind(|line| line.starts_with('{')) else {
        if output.status.success() {
            return Err(Error::InvalidOutput);
        }
        return Err(Error::Failed(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    };
    let json = serde_json::from_str::<Value>(line)?;
    if is_flat
        && let Some(entries) = json["entries"].as_array()
        && entries
            .iter()
            .any(|entry| entry["ie_key"].as_str() == Some("YoutubeTab"))
    {
        let mut error = None;
        let mut results = Vec::new();
        for entry in entries {
            if entry["ie_key"].as_str() == Some("YoutubeTab")
                && let Some(tab) = entry["url"].as_str()
            {
                match run(
                    tab,
                    suggested_save_folder,
                    suggested_filename,
                    credential,
                    output_callback,
                    cancellation_token,
                ) {
                    Ok(result) => results.push(result),
                    Err(Error::Config(error)) => return Err(Error::Config(error)),
                    Err(Error::Process(process::Error::Cancelled)) => {
                        return Err(process::Error::Cancelled.into());
                    }
                    Err(e) => error = Some(e),
                }
            } else if entry.is_object() {
                results.push(Result::from_ytdlp_json(
                    entry,
                    &discovery_options,
                    &url,
                    suggested_save_folder,
                    "",
                ));
            }
        }
        if results.is_empty()
            && let Some(error) = error
        {
            return Err(error);
        }
        return Ok(Result::from_results(
            url,
            json["title"].as_str().unwrap_or(suggested_filename),
            results,
        ));
    }
    Ok(Result::from_ytdlp_json(
        &json,
        &discovery_options,
        url,
        suggested_save_folder,
        suggested_filename,
    ))
}
