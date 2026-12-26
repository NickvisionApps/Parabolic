use crate::{config, deno, translation, update, window, ytdlp};
use semver::Version;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
    thread,
};

pub const CHANGELOG: &str = "- Rewrote Parabolic from C# to Rust and GPUI
- Improved the storage of credentials directly to the system's keyring
- Improved detection of Firefox cookies on Linux when using Cookies from Browser option
- Fixed an issue where cropping audio thumbnails failed
- Fixed an issue where downloads with very long titles failed because the file name was too long";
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
    Translation(#[from] translation::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
    #[error("an update check thread panicked")]
    UpdateThread,
    #[error(transparent)]
    Ytdlp(#[from] ytdlp::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeploymentMode {
    AppImage,
    Flatpak,
    Local,
    MacOsBundle,
    Wsl,
}

#[derive(Debug, Clone, Default)]
pub struct Info {
    latest_app_update: Option<update::Info>,
    latest_deno_update: Option<update::Info>,
    latest_ytdlp_update: Option<update::Info>,
    window_options: window::Options,
}

impl Info {
    pub fn latest_app_update(&self) -> Option<&update::Info> {
        self.latest_app_update.as_ref()
    }

    pub fn latest_deno_update(&self) -> Option<&update::Info> {
        self.latest_deno_update.as_ref()
    }

    pub fn latest_ytdlp_update(&self) -> Option<&update::Info> {
        self.latest_ytdlp_update.as_ref()
    }

    pub fn window_options(&self) -> &window::Options {
        &self.window_options
    }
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
    progress: impl Fn(u64, u64),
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

pub fn start() -> Result<Info, Error> {
    translation::use_user_language()?;
    let window_options = config::window_options()?;
    if !config::update_options()?.automatically_check_for_updates() {
        Ok(Info {
            latest_app_update: None,
            latest_deno_update: None,
            latest_ytdlp_update: None,
            window_options,
        })
    } else {
        thread::scope(|scope| {
            let app = scope.spawn(check_for_updates);
            let deno = scope.spawn(deno::check_for_updates);
            let ytdlp = scope.spawn(ytdlp::check_for_updates);
            let app = app.join().map_err(|_| Error::UpdateThread);
            let deno = deno.join().map_err(|_| Error::UpdateThread);
            let ytdlp = ytdlp.join().map_err(|_| Error::UpdateThread);
            Ok(Info {
                latest_app_update: app??,
                latest_deno_update: deno??,
                latest_ytdlp_update: ytdlp??,
                window_options,
            })
        })
    }
}
