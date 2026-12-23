#[cfg(target_os = "linux")]
use crate::info;
use serde_repr::{Deserialize_repr, Serialize_repr};
#[cfg(target_os = "linux")]
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Browser {
    #[default]
    None,
    Brave,
    Chrome,
    Chromium,
    Edge,
    Firefox,
    Opera,
    Vivaldi,
    Whale,
}

impl Browser {
    pub fn to_argument_string(&self) -> String {
        let browser = match self {
            Browser::None => "",
            Browser::Brave => "brave",
            Browser::Chrome => "chrome",
            Browser::Chromium => "chromium",
            Browser::Edge => "edge",
            Browser::Firefox => "firefox",
            Browser::Opera => "opera",
            Browser::Vivaldi => "vivaldi",
            Browser::Whale => "whale",
        };
        #[cfg(target_os = "linux")]
        {
            if *info::APP_DEPLOYMENT_MODE == info::DeploymentMode::Flatpak
                && let Some(home) = dirs::home_dir()
            {
                let path = match self {
                    Browser::None => PathBuf::default(),
                    Browser::Brave => home
                        .join(".config")
                        .join("BraveSoftware")
                        .join("Brave-Browser"),
                    Browser::Chrome => home.join(".config").join("google-chrome"),
                    Browser::Chromium => home.join(".config").join("chromium"),
                    Browser::Edge => home.join(".config").join("microsoft-edge"),
                    Browser::Firefox => [
                        home.join(".mozilla").join("firefox"),
                        home.join(".config").join("mozilla").join("firefox"),
                        home.join("snap")
                            .join("firefox")
                            .join("common")
                            .join(".mozilla")
                            .join("firefox"),
                    ]
                    .into_iter()
                    .find(|p| p.exists())
                    .unwrap_or_default(),
                    Browser::Opera => home.join(".config").join("opera"),
                    Browser::Vivaldi => home.join(".config").join("vivaldi"),
                    Browser::Whale => home.join(".config").join("naver-whale"),
                };
                if path.exists() {
                    return format!("{}:{}", browser, path.display());
                }
            }
        }
        browser.to_owned()
    }
}
