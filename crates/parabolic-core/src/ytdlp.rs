use crate::{app, config, deno, dependencies, ffmpeg, keyring, process::CancellationToken, update};
use semver::Version;
use serde::Deserialize;
#[cfg(target_family = "unix")]
use std::os::unix::fs::PermissionsExt;
use std::{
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
static MARKED_OUTDATED: AtomicBool = AtomicBool::new(false);
static EXECUTABLE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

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

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    let mut latest: Option<update::Info> = None;
    if config::update_options()?.allow_preview_updates() {
        latest = update::check_for_updates(
            "yt-dlp",
            "yt-dlp-nightly-builds",
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            "yt-dlp_linux_aarch64",
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            "yt-dlp_linux",
            #[cfg(all(
                target_os = "macos",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            "yt-dlp_macos",
            #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
            "yt-dlp_arm64.exe",
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            "yt-dlp.exe",
            #[cfg(not(all(
                any(target_os = "linux", target_os = "macos", target_os = "windows"),
                any(target_arch = "aarch64", target_arch = "x86_64")
            )))]
            compile_error!("unsupported platform"),
            false,
            true,
        )?;
    }
    if latest.is_none() {
        latest = update::check_for_updates(
            "yt-dlp",
            "yt-dlp",
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            "yt-dlp_linux_aarch64",
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            "yt-dlp_linux",
            #[cfg(all(
                target_os = "macos",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            "yt-dlp_macos",
            #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
            "yt-dlp_arm64.exe",
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            "yt-dlp.exe",
            #[cfg(not(all(
                any(target_os = "linux", target_os = "macos", target_os = "windows"),
                any(target_arch = "aarch64", target_arch = "x86_64")
            )))]
            compile_error!("unsupported platform"),
            false,
            false,
        )?;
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
    update: &update::Info,
    progress: &update::ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<PathBuf, Error> {
    let directory = dirs::data_dir().ok_or(Error::DataDirectory)?;
    let temporary = update::download_update(update, &directory, progress, cancellation_token)?;
    #[cfg(target_family = "unix")]
    temporary
        .as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o755))?;
    temporary.as_file().sync_all()?;
    let destination = directory.join(format!("yt-dlp{}", env::consts::EXE_SUFFIX));
    temporary
        .persist(&destination)
        .map_err(|error| error.error)?;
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
        let global = dependencies::find("yt-dlp", dependencies::SearchOption::Global);
        match dependencies::find("yt-dlp", dependencies::SearchOption::Local) {
            Some(local)
                if global.as_ref().is_none_or(|global| {
                    dependencies::version(global, "--version", 0)
                        .ok()
                        .map(|version| (version.major, version.minor, version.patch))
                        <= dependencies::version(&local, "--version", 0)
                            .ok()
                            .map(|version| (version.major, version.minor, version.patch))
                }) =>
            {
                local
            }
            _ => global.unwrap_or_else(|| PathBuf::from("yt-dlp")),
        }
    })
    .clone()
}

pub fn normalize_youtube_language(language: &str) -> Option<&'static str> {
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
            [
                "af", "am", "ar", "as", "az", "be", "bg", "bn", "bs", "ca", "cs", "da", "de", "el",
                "en", "en-GB", "en-IN", "es", "es-419", "es-US", "et", "eu", "fa", "fi", "fil",
                "fr", "fr-CA", "gl", "gu", "hi", "hr", "hu", "hy", "id", "is", "it", "iw", "ja",
                "ka", "kk", "km", "kn", "ko", "ky", "lo", "lt", "lv", "mk", "ml", "mn", "mr", "ms",
                "my", "ne", "nl", "no", "or", "pa", "pl", "pt", "pt-PT", "ro", "ru", "si", "sk",
                "sl", "sq", "sr", "sr-Latn", "sv", "sw", "ta", "te", "th", "tr", "uk", "ur", "uz",
                "vi", "zh-CN", "zh-HK", "zh-TW", "zu",
            ]
            .into_iter()
            .find(|supported| *supported == code)
        })
}

pub fn mark_outdated() {
    MARKED_OUTDATED.store(true, Ordering::Relaxed);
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
