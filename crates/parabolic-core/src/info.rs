use semver::Version;
use std::{env, fs, path::Path, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeploymentMode {
    AppImage,
    Flatpak,
    Local,
    MacOsBundle,
    Wsl,
}

pub const APP_CHANGELOG: &str = "- Rewrote Parabolic from C# to Rust and GPUI
- Improved the storage of credentials directly to the system's keyring
- Improved detection of Firefox cookies on Linux when using Cookies from Browser option
- Fixed an issue where cropping audio thumbnails failed
- Fixed an issue where downloads with very long titles failed because the file name was too long";
pub static APP_DEPLOYMENT_MODE: LazyLock<DeploymentMode> = LazyLock::new(|| {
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
pub const APP_DESCRIPTION: &str = "Download web video and audio";
pub const APP_DISCUSSIONS_URL: &str = "https://github.com/NickvisionApps/Parabolic/discussions";
pub const APP_ID: &str = "org.nickvision.tubeconverter";
pub const APP_ISSUES_URL: &str = "https://github.com/NickvisionApps/Parabolic/issues";
pub const APP_NAME: &str = "Nickvision Parabolic";
pub const APP_REPO_NAME: &str = "Parabolic";
pub const APP_REPO_OWNER: &str = "NickvisionApps";
pub const APP_REPO_URL: &str = "https://github.com/NickvisionApps/Parabolic";
pub const APP_SHORT_NAME: &str = "Parabolic";
pub static APP_VERSION: LazyLock<Version> = LazyLock::new(|| {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_else(|_| Version::new(0, 0, 0))
});
