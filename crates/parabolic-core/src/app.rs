use crate::{
    config::{self, Configure},
    deno,
    process::CancellationToken,
    translation, update, ytdlp,
};
use semver::Version;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub const CHANGELOG: &str = include_str!("../../../resources/CHANGELOG.md");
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
pub const DISCUSSIONS_URL: &str = "https://github.com/NickvisionApps/Parabolic/discussions";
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

pub fn check_for_updates() -> Result<Option<update::Release>, Error> {
    let mut failure = None;
    if !cfg!(target_os = "linux") || *DEPLOYMENT_MODE == DeploymentMode::AppImage {
        match update::check_for_updates(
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
            update::Options::load()?.allow_preview_updates(),
            false,
        ) {
            Ok(Some(release)) if release.version().cmp_precedence(&VERSION).is_gt() => {
                return Ok(Some(release));
            }
            Ok(_) => {}
            Err(error) => failure = Some(Error::from(error)),
        }
    }
    match ytdlp::check_for_updates() {
        Ok(Some(release)) => return Ok(Some(release)),
        Ok(None) => {}
        Err(error) => {
            failure.get_or_insert_with(|| Error::from(error));
        }
    }
    match deno::check_for_updates() {
        Ok(Some(release)) => return Ok(Some(release)),
        Ok(None) => {}
        Err(error) => {
            failure.get_or_insert_with(|| Error::from(error));
        }
    }
    failure.map_or(Ok(None), Err)
}

pub fn description() -> String {
    translation::_g("Download web video and audio")
}

pub fn disclaimer() -> String {
    translation::_p(
        "AppName",
        "Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.",
    )
}

pub fn download_update(
    update: &update::Release,
    progress: &update::ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<PathBuf, Error> {
    match update.component() {
        update::Component::App => {
            let directory = dirs::cache_dir()
                .ok_or(Error::CacheDirectory)?
                .join(REPO_OWNER)
                .join(REPO_NAME);
            let destination = directory.join(
                Path::new(update.asset_name())
                    .file_name()
                    .ok_or(Error::InvalidAsset)?,
            );
            update::download_update(update, &directory, progress, cancellation_token)?
                .persist(&destination)
                .map_err(|error| error.error)?;
            Ok(destination)
        }
        update::Component::Deno => Ok(deno::download_update(update, progress, cancellation_token)?),
        update::Component::Ytdlp => Ok(ytdlp::download_update(
            update,
            progress,
            cancellation_token,
        )?),
    }
}
