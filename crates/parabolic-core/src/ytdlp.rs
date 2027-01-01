use crate::{
    app,
    config::{self, Configure},
    deno, dependencies, ffmpeg, keyring,
    process::CancellationToken,
    update,
};
use semver::Version;
use serde::{Deserialize, de::IgnoredAny};
use serde_with::{DefaultOnError, VecSkipError, serde_as};
use std::{
    collections::HashMap,
    env,
    ffi::{OsStr, OsString},
    io, mem,
    path::PathBuf,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

pub const PROGRESS_PREFIX: &str = "[Parabolic] Progress;";
pub const YOUTUBE_COOKIES_PLAYER_CLIENTS: &str = "youtube:player_client=default,web_embedded";
static EXECUTABLE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static MARKED_OUTDATED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("the data directory could not be determined")]
    DataDirectory,
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
}

#[serde_as]
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Format {
    #[serde_as(deserialize_as = "DefaultOnError")]
    acodec: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    ext: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    filesize: Option<u64>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    format_id: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    format_note: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    fps: Option<f64>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    language: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    protocol: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    resolution: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    tbr: Option<f64>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    vcodec: Option<String>,
}

#[serde_as]
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Media {
    #[serde_as(deserialize_as = "DefaultOnError")]
    automatic_captions: Option<HashMap<String, IgnoredAny>>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    display_id: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    duration: Option<f64>,
    #[serde_as(deserialize_as = "DefaultOnError<Option<VecSkipError<_>>>")]
    entries: Option<Vec<Media>>,
    #[serde_as(deserialize_as = "DefaultOnError<Option<VecSkipError<_>>>")]
    formats: Option<Vec<Format>>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    id: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    ie_key: Option<String>,
    #[serde(rename = "_type")]
    #[serde_as(deserialize_as = "DefaultOnError")]
    kind: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    playlist_index: Option<u64>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    subtitles: Option<HashMap<String, IgnoredAny>>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    thumbnail: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError<Option<VecSkipError<_>>>")]
    thumbnails: Option<Vec<Thumbnail>>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    title: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    url: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnError")]
    webpage_url: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Progress {
    downloaded_bytes: Option<f64>,
    eta: Option<f64>,
    speed: Option<f64>,
    status: Option<String>,
    total_bytes: Option<f64>,
    total_bytes_estimate: Option<f64>,
}

#[serde_as]
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Thumbnail {
    #[serde_as(deserialize_as = "DefaultOnError")]
    url: Option<String>,
}

impl Format {
    pub fn acodec(&self) -> Option<&str> {
        self.acodec.as_deref()
    }

    pub fn ext(&self) -> Option<&str> {
        self.ext.as_deref()
    }

    pub fn filesize(&self) -> Option<u64> {
        self.filesize
    }

    pub fn format_id(&self) -> Option<&str> {
        self.format_id.as_deref()
    }

    pub fn format_note(&self) -> Option<&str> {
        self.format_note.as_deref()
    }

    pub fn fps(&self) -> Option<f64> {
        self.fps
    }

    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    pub fn protocol(&self) -> Option<&str> {
        self.protocol.as_deref()
    }

    pub fn resolution(&self) -> Option<&str> {
        self.resolution.as_deref()
    }

    pub fn tbr(&self) -> Option<f64> {
        self.tbr
    }

    pub fn vcodec(&self) -> Option<&str> {
        self.vcodec.as_deref()
    }
}

impl Media {
    pub fn automatic_captions(&self) -> impl Iterator<Item = &str> {
        self.automatic_captions
            .iter()
            .flat_map(HashMap::keys)
            .map(String::as_str)
    }

    pub fn display_id(&self) -> Option<&str> {
        self.display_id.as_deref()
    }

    pub fn duration(&self) -> Option<f64> {
        self.duration
    }

    pub fn entries(&self) -> Option<&[Media]> {
        self.entries.as_deref()
    }

    pub fn formats(&self) -> Option<&[Format]> {
        self.formats.as_deref()
    }

    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    pub fn ie_key(&self) -> Option<&str> {
        self.ie_key.as_deref()
    }

    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    pub fn playlist_index(&self) -> Option<u64> {
        self.playlist_index
    }

    pub fn subtitles(&self) -> impl Iterator<Item = &str> {
        self.subtitles
            .iter()
            .flat_map(HashMap::keys)
            .map(String::as_str)
    }

    pub fn thumbnail(&self) -> Option<&str> {
        self.thumbnail.as_deref()
    }

    pub fn thumbnails(&self) -> Option<&[Thumbnail]> {
        self.thumbnails.as_deref()
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn webpage_url(&self) -> Option<&str> {
        self.webpage_url.as_deref()
    }
}

impl Progress {
    pub fn from_line(line: &str) -> Option<Self> {
        serde_json::from_str::<Self>(line.strip_prefix(PROGRESS_PREFIX)?)
            .ok()
            .filter(|progress| {
                progress
                    .status
                    .as_deref()
                    .is_some_and(|status| status != "finished" && status != "processing")
            })
    }

    pub fn downloaded_bytes(&self) -> f64 {
        self.downloaded_bytes.unwrap_or_default()
    }

    pub fn eta(&self) -> Option<f64> {
        self.eta
    }

    pub fn speed(&self) -> f64 {
        self.speed.unwrap_or_default()
    }

    pub fn total_bytes(&self) -> Option<f64> {
        self.total_bytes.or(self.total_bytes_estimate)
    }
}

impl Thumbnail {
    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }
}

pub fn arguments(
    url: impl Into<OsString>,
    credential: Option<&keyring::Credential>,
    additional: Vec<OsString>,
    user_arguments: &str,
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        url.into(),
        "--ignore-config".into(),
        "--ffmpeg-location".into(),
        ffmpeg::executable_path().into(),
        "--js-runtimes".into(),
        OsString::from_iter([OsStr::new("deno:"), deno::executable_path().as_os_str()]),
    ];
    if cfg!(windows) {
        arguments.push("--encoding".into());
        arguments.push("utf-8".into());
    }
    if let Some(plugins) = plugins_path() {
        arguments.push("--plugin-dir".into());
        arguments.push(plugins.into_os_string());
    }
    arguments.extend(additional);
    if let Some(credential) = credential
        && !credential.password().is_empty()
    {
        if credential.username().is_empty() {
            arguments.push("--video-password".into());
            arguments.push(credential.password().into());
        } else {
            arguments.push("--username".into());
            arguments.push(credential.username().into());
            arguments.push("--password".into());
            arguments.push(credential.password().into());
        }
    }
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for c in user_arguments.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
            has_token = true;
        } else if !in_quotes && matches!(c, ' ' | '\t'..='\r') {
            if has_token {
                arguments.push(mem::take(&mut current).into());
                has_token = false;
            }
        } else {
            current.push(c);
            has_token = true;
        }
    }
    if has_token {
        arguments.push(current.into());
    }
    arguments
}

pub fn check_for_updates() -> Result<Option<update::Release>, Error> {
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    const ASSET_NAME: &str = "yt-dlp_linux_aarch64";
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    const ASSET_NAME: &str = "yt-dlp_linux";
    #[cfg(all(
        target_os = "macos",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    const ASSET_NAME: &str = "yt-dlp_macos";
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    const ASSET_NAME: &str = "yt-dlp_arm64.exe";
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    const ASSET_NAME: &str = "yt-dlp.exe";
    #[cfg(not(all(
        any(target_os = "linux", target_os = "macos", target_os = "windows"),
        any(target_arch = "aarch64", target_arch = "x86_64")
    )))]
    compile_error!("unsupported platform");
    let mut latest: Option<update::Release> = None;
    if update::Options::load()?.allow_preview_updates() {
        latest =
            update::check_for_updates("yt-dlp", "yt-dlp-nightly-builds", ASSET_NAME, false, true)?;
    }
    if latest.is_none() {
        latest = update::check_for_updates("yt-dlp", "yt-dlp", ASSET_NAME, false, false)?;
    }
    Ok(latest
        .filter(|update| {
            MARKED_OUTDATED.load(Ordering::Relaxed)
                || version().ok().as_ref().is_none_or(|version| {
                    update.version().cmp_precedence(version).is_gt()
                        || (version.pre.is_empty()
                            && !update.version().pre.is_empty()
                            && (
                                update.version().major,
                                update.version().minor,
                                update.version().patch,
                            ) == (version.major, version.minor, version.patch))
                })
        })
        .map(|mut update| {
            if let Some(changelog) = update
                .changelog()
                .split_once("</summary>")
                .map(|(_, changelog)| changelog.replace("</details>", "").trim().to_owned())
            {
                update.set_changelog(changelog);
            }
            update
        }))
}

pub fn download_update(
    update: &update::Release,
    progress: &update::ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<PathBuf, Error> {
    let directory = dirs::data_dir().ok_or(Error::DataDirectory)?;
    let temporary = update::download_update(update, &directory, progress, cancellation_token)?;
    let destination = dependencies::install(temporary, &directory, "yt-dlp")?;
    *EXECUTABLE_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = None;
    MARKED_OUTDATED.store(false, Ordering::Relaxed);
    Ok(destination)
}

pub fn executable_path() -> PathBuf {
    let mut path = EXECUTABLE_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    path.take_if(|path| !path.is_file());
    path.get_or_insert_with(|| {
        dependencies::find_newest("yt-dlp", |path| {
            dependencies::version(path, "--version", 0)
                .ok()
                .map(|version| Version::new(version.major, version.minor, version.patch))
        })
    })
    .clone()
}

pub fn mark_outdated() {
    MARKED_OUTDATED.store(true, Ordering::Relaxed);
}

pub fn normalize_youtube_language(language: &str) -> Option<&'static str> {
    const SUPPORTED_LANGUAGES: &[&str] = &[
        "af", "am", "ar", "as", "az", "be", "bg", "bn", "bs", "ca", "cs", "da", "de", "el", "en",
        "en-GB", "en-IN", "es", "es-419", "es-US", "et", "eu", "fa", "fi", "fil", "fr", "fr-CA",
        "gl", "gu", "hi", "hr", "hu", "hy", "id", "is", "it", "iw", "ja", "ka", "kk", "km", "kn",
        "ko", "ky", "lo", "lt", "lv", "mk", "ml", "mn", "mr", "ms", "my", "ne", "nl", "no", "or",
        "pa", "pl", "pt", "pt-PT", "ro", "ru", "si", "sk", "sl", "sq", "sr", "sr-Latn", "sv", "sw",
        "ta", "te", "th", "tr", "uk", "ur", "uz", "vi", "zh-CN", "zh-HK", "zh-TW", "zu",
    ];
    [language, language.split('-').next().unwrap_or_default()]
        .into_iter()
        .map(|code| match code {
            "he" => "iw",
            "nb" | "nb-NO" => "no",
            "pt" => {
                if language == "pt" || language.split('-').any(|subtag| subtag == "BR") {
                    "pt"
                } else {
                    "pt-PT"
                }
            }
            "sr" => {
                if language.split('-').any(|subtag| subtag == "Latn") {
                    "sr-Latn"
                } else {
                    "sr"
                }
            }
            "tl" => "fil",
            "zh" => {
                if language.split('-').any(|subtag| subtag == "Hans") {
                    "zh-CN"
                } else if language
                    .split('-')
                    .any(|subtag| matches!(subtag, "HK" | "MO"))
                {
                    "zh-HK"
                } else if language
                    .split('-')
                    .any(|subtag| matches!(subtag, "Hant" | "TW"))
                {
                    "zh-TW"
                } else {
                    "zh-CN"
                }
            }
            code => code,
        })
        .find_map(|code| {
            SUPPORTED_LANGUAGES
                .iter()
                .copied()
                .find(|supported| *supported == code)
        })
}

pub fn plugins_path() -> Option<PathBuf> {
    env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent().map(|directory| match *app::DEPLOYMENT_MODE {
                app::DeploymentMode::AppImage | app::DeploymentMode::Flatpak => directory
                    .join("..")
                    .join("share")
                    .join(app::ID)
                    .join("plugins"),
                app::DeploymentMode::Local | app::DeploymentMode::Wsl => directory.join("plugins"),
                app::DeploymentMode::MacOsBundle => {
                    directory.join("..").join("Resources").join("plugins")
                }
            })
        })
        .filter(|plugins| plugins.exists())
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 0).map_err(Error::from)
}
