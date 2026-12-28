use crate::{config, update};
use semver::Version;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub const CHANGELOG: &str =
    "- Rewrote Parabolic from C# to Rust with a native user interface for each platform
- Added an option to use DeArrow to discover community titles for YouTube videos
- Added an option to flatten playlists for faster playlist discovery
- Added support for URLs entered without https://
- Improved the storage of credentials directly to the system's keyring
- Improved detection of Firefox cookies on Linux when using Cookies from Browser option
- Improved translation of YouTube metadata and chapters to use the closest language YouTube supports, such as English for American English
- Improved download delays to apply only to YouTube, with longer delays for auto-generated subtitles to reduce too many requests errors
- Improved discovery progress reporting to show what yt-dlp is doing, including warnings and the number of playlist items processed
- Fixed an issue where channel tabs and nested playlists were listed as single items instead of their videos
- Fixed an issue where playlist downloads used expiring media links instead of each video's page, which could fail with a requested format is not available error
- Fixed an issue where cropping audio thumbnails failed
- Fixed an issue where downloads with very long titles failed because the file name was too long
- Fixed an issue where custom discovery arguments that print extra output, such as --list-formats, caused discovery to fail
- Fixed an issue where TikTok photo post URLs were reported as unsupported instead of offering their audio
- Fixed an issue where start and end times were ignored for audio downloads and single-file video downloads. SponsorBlock is now skipped when start and end times are set";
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
    #[error("the asset name is invalid")]
    InvalidAsset,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
}

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    Ok(update::check_for_updates(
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
    .filter(|update| update.version().cmp_precedence(&VERSION).is_gt()))
}

pub fn debugging_information() -> String {
    String::new()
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
