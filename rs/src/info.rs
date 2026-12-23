use semver::Version;
use std::sync::LazyLock;

pub const APP_CHANGELOG: &str = "- Rewrote Parabolic from C# to C++ and Qt6
- Improved the storage of credentials directly to the system's keyring
- Fixed an issue where cropping audio thumbnails failed";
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
