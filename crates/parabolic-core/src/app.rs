use crate::{aria2, config, database, deno, ffmpeg, network, translation, update, ytdlp};
use semver::Version;
use serde_json::Value;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub const CHANGELOG: &str =
    "- Rewrote Parabolic in Rust, with a native interface for each platform
- Added DeArrow support for community-made YouTube titles
- Added an option to flatten playlists for faster discovery
- Added support for URLs without https://
- Updated FFmpeg to 9.1
- Improved credential storage by saving directly to the system keyring
- Improved Firefox cookie detection on Linux
- Improved proxy support by using the system proxy when no proxy URL is set
- Improved YouTube title and chapter translations by using the closest supported language, such as English for American English
- Improved download delays: now only for YouTube, and longer for auto-generated subtitles to avoid too many requests errors
- Improved discovery progress to show yt-dlp activity, warnings and playlist item counts
- Fixed channel tabs and nested playlists appearing as single items
- Fixed playlist downloads failing with requested format is not available
- Fixed audio thumbnail cropping
- Fixed downloads failing for very long titles
- Fixed discovery failing with custom arguments such as --list-formats
- Fixed TikTok photo posts being unsupported (you can now download their audio)
- Fixed start and end times being ignored for some downloads (SponsorBlock is skipped when they are set)
- Fixed only English audio being available for Gaia videos
- Fixed some YouTube subtitles, such as styled English ones, not being listed when using cookies
- Fixed thumbnails and update checks not using the proxy URL
- Fixed downloads failing when aria2 is used with a SOCKS proxy
- Fixed browser impersonation not working in the Flatpak version
- Fixed some Facebook videos failing with cannot parse data
- Fixed resumed downloads failing with requested range not satisfiable
- Fixed some downloads failing with HTTP Error 403: Forbidden by retrying them in smaller chunks
- Fixed discovery never finishing on some Windows systems when a thumbnail is in the WebP format";
pub const COPYRIGHT: &str = "Copyright (c) 2021-2027 Nickvision";
pub static DEPLOYMENT_MODE: LazyLock<DeploymentMode> = LazyLock::new(|| {
    if cfg!(target_os = "macos")
        && env::current_exe().is_ok_and(|path| {
            path.ancestors()
                .nth(3)
                .and_then(Path::extension)
                .is_some_and(|extension| extension == "app")
        })
    {
        DeploymentMode::MacOsBundle
    } else if cfg!(target_os = "linux") && fs::exists("/.flatpak-info").unwrap_or_default() {
        DeploymentMode::Flatpak
    } else if cfg!(target_os = "linux") && env::var_os("APPIMAGE").is_some() {
        DeploymentMode::AppImage
    } else if cfg!(target_os = "linux")
        && fs::exists("/proc/sys/fs/binfmt_misc/WSLInterop").unwrap_or_default()
    {
        DeploymentMode::Wsl
    } else {
        DeploymentMode::Local
    }
});
pub const DESCRIPTION: &str = "Download web video and audio";
pub const DISCUSSIONS_URL: &str = "https://github.com/NickvisionApps/Parabolic/discussions";
pub const ICON_SVG: &[u8] = include_bytes!("../../../resources/org.nickvision.tubeconverter.svg");
pub const ID: &str = "org.nickvision.tubeconverter";
pub const ISSUES_URL: &str = "https://github.com/NickvisionApps/Parabolic/issues";
pub const NAME: &str = "Nickvision Parabolic";
pub const REPO_NAME: &str = "Parabolic";
pub const REPO_OWNER: &str = "NickvisionApps";
pub const REPO_URL: &str = "https://github.com/NickvisionApps/Parabolic";
pub const SHORT_NAME: &str = "Parabolic";
pub static VERSION: LazyLock<Version> = LazyLock::new(|| {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_else(|_| Version::new(0, 0, 0))
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeploymentMode {
    AppImage,
    Flatpak,
    Local,
    MacOsBundle,
    Wsl,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the cache directory could not be determined")]
    CacheDirectory,
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error(transparent)]
    Deno(#[from] deno::Error),
    #[error("the asset name is invalid")]
    InvalidAsset,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
    #[error(transparent)]
    Ytdlp(#[from] ytdlp::Error),
}

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    if let Some(info) = update::check_for_updates(
        REPO_OWNER,
        REPO_NAME,
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        "NickvisionParabolic-arm64.AppImage",
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        "NickvisionParabolic-x64.AppImage",
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        "NickvisionParabolic-arm64.dmg",
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        "NickvisionParabolic-x64.dmg",
        #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
        "NickvisionParabolicSetup-arm64.exe",
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        "NickvisionParabolicSetup-x64.exe",
        #[cfg(not(all(
            any(target_os = "linux", target_os = "macos", target_os = "windows"),
            any(target_arch = "aarch64", target_arch = "x86_64")
        )))]
        compile_error!("unsupported platform"),
        config::update_options()?.allow_preview_updates(),
        false,
    )?
    .filter(|update| update.version().cmp_precedence(&VERSION).is_gt())
    {
        return Ok(Some(info));
    }
    if let Some(info) = ytdlp::check_for_updates()? {
        return Ok(Some(info));
    }
    Ok(deno::check_for_updates()?)
}

pub fn debugging_information() -> String {
    let mut lines = vec![
        "## System".to_owned(),
        format!("- Version: `{}`", *VERSION),
        format!(
            "- Operating System: `{}`",
            whoami::distro().unwrap_or_else(|error| format!("unknown ({error})"))
        ),
        format!("- Architecture: `{}`", env::consts::ARCH),
        format!("- Deployment Mode: `{:?}`", *DEPLOYMENT_MODE),
        format!(
            "- Running From: `{}`",
            env::current_exe().unwrap_or_default().display()
        ),
        format!(
            "- System Locale: `{}`",
            sys_locale::get_locale().unwrap_or_else(|| "unknown".to_owned())
        ),
        format!("- App Language: `{}`", translation::current_language()),
        match config::network_options() {
            Ok(options) => format!(
                "- Proxy Source: `{}`",
                if !options.proxy_url().is_empty() {
                    "settings"
                } else if network::has_proxy_environment_variable() {
                    "environment"
                } else if network::system_proxy_url().is_some() {
                    "system"
                } else {
                    "not detected"
                }
            ),
            Err(error) => format!("- Proxy Source: `{error}`"),
        },
        String::new(),
        "## Dependencies".to_owned(),
        match ytdlp::version() {
            Ok(version) => format!(
                "- yt-dlp: `{version} ({})`",
                ytdlp::executable_path().display()
            ),
            Err(error) => format!(
                "- yt-dlp: `unavailable: {error} ({})`",
                ytdlp::executable_path().display()
            ),
        },
        match ffmpeg::version() {
            Ok(version) => format!(
                "- ffmpeg: `{version} ({})`",
                ffmpeg::executable_path().display()
            ),
            Err(error) => format!(
                "- ffmpeg: `unavailable: {error} ({})`",
                ffmpeg::executable_path().display()
            ),
        },
        match aria2::version() {
            Ok(version) => format!(
                "- aria2c: `{version} ({})`",
                aria2::executable_path().display()
            ),
            Err(error) => format!(
                "- aria2c: `unavailable: {error} ({})`",
                aria2::executable_path().display()
            ),
        },
        match deno::version() {
            Ok(version) => format!(
                "- deno: `{version} ({})`",
                deno::executable_path().display()
            ),
            Err(error) => format!(
                "- deno: `unavailable: {error} ({})`",
                deno::executable_path().display()
            ),
        },
        format!(
            "- yt-dlp Plugins: `{}`",
            match ytdlp::plugins_path().map(fs::read_dir) {
                Some(Ok(entries)) => {
                    let mut names: Vec<_> = entries
                        .flatten()
                        .filter(|entry| entry.path().is_dir())
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .collect();
                    names.sort();
                    names.join(", ")
                }
                Some(Err(error)) => error.to_string(),
                None => "not found".to_owned(),
            }
        ),
        String::new(),
        "## Database".to_owned(),
        format!("- Path: `{}`", database::path().display()),
    ];
    match database::connect() {
        Ok(connection) => {
            for (label, query) in [
                ("Schema Version", "PRAGMA user_version"),
                ("History Records", "SELECT COUNT(*) FROM history"),
                ("Recoverable Downloads", "SELECT COUNT(*) FROM recovery"),
                ("Credentials", "SELECT COUNT(*) FROM credentials"),
            ] {
                match connection.query_row(query, [], |row| row.get::<_, i64>(0)) {
                    Ok(value) => lines.push(format!("- {label}: `{value}`")),
                    Err(error) => lines.push(format!("- {label}: `{error}`")),
                }
            }
        }
        Err(error) => lines.push(format!("- Error: `{error}`")),
    }
    lines.push(String::new());
    lines.push("## Settings".to_owned());
    match config::get_all_raw() {
        Ok(settings) => {
            for (key, mut value) in settings {
                redact(&mut value);
                lines.push(format!("- `{key} = {value}`"));
            }
        }
        Err(error) => lines.push(format!("- `{error}`")),
    }
    let mut report = lines.join("\n");
    if let Some(home) = dirs::home_dir().filter(|home| home.parent().is_some()) {
        let home = home.to_string_lossy();
        if cfg!(windows) {
            for home in [home.replace('\\', "\\\\"), home.into_owned()] {
                let home = home.replace('/', "\\").to_ascii_lowercase();
                while let Some(index) = report.replace('/', "\\").to_ascii_lowercase().find(&home) {
                    report.replace_range(index..index + home.len(), "~");
                }
            }
        } else {
            report = report.replace(home.as_ref(), "~");
        }
    }
    report
}

pub fn download_update(
    update: &update::Info,
    progress: &update::ProgressCallback,
) -> Result<PathBuf, Error> {
    let directory = dirs::cache_dir()
        .ok_or(Error::CacheDirectory)?
        .join(REPO_OWNER)
        .join(REPO_NAME);
    let destination = directory.join(
        Path::new(update.asset_name())
            .file_name()
            .ok_or(Error::InvalidAsset)?,
    );
    update::download_update(update, &directory, progress)?
        .persist(&destination)
        .map_err(|error| error.error)?;
    Ok(destination)
}

pub fn icon_ico_path() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent().map(|directory| match *DEPLOYMENT_MODE {
                DeploymentMode::AppImage | DeploymentMode::Flatpak => {
                    directory.join("..").join("share").join(ID).join("icon.ico")
                }
                DeploymentMode::Local | DeploymentMode::Wsl => directory.join("icon.ico"),
                DeploymentMode::MacOsBundle => {
                    directory.join("..").join("Resources").join("icon.ico")
                }
            })
        })
        .unwrap_or_default()
}

fn redact(value: &mut Value) {
    match value {
        Value::Array(values) => values.iter_mut().for_each(redact),
        Value::Object(object) => {
            for (key, value) in object {
                if let Value::String(text) = value {
                    if matches!(key.as_str(), "args" | "ytdlpArguments") && !text.is_empty() {
                        *text = "<redacted>".to_owned();
                    } else if key.as_str() == "proxyUrl"
                        && let Some((credentials, address)) = text.rsplit_once('@')
                    {
                        *text = match credentials.split_once("://") {
                            Some((scheme, _)) => format!("{scheme}://<redacted>@{address}"),
                            None => format!("<redacted>@{address}"),
                        };
                    }
                } else {
                    redact(value);
                }
            }
        }
        _ => {}
    }
}
