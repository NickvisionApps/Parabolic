#[cfg(target_os = "linux")]
use crate::app;
use crate::translation;
use ini::{Ini, ParseOption};
use serde_repr::{Deserialize_repr, Serialize_repr};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::{fmt, fs, path::PathBuf};
use strum::VariantArray;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Browser {
    None,
    Brave,
    Chrome,
    Chromium,
    Edge,
    Firefox,
    Opera,
    Vivaldi,
    Whale,
    Safari,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FirefoxProfilePriority {
    DefaultProfile,
    Install,
    OtherProfile,
}

impl Browser {
    #[cfg(target_os = "linux")]
    fn add_flatpak_roots(self, home: &Path, roots: &mut Vec<PathBuf>) {
        match self {
            Self::Brave => {
                roots.push(
                    home.join(".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser"),
                );
            }
            Self::Chrome => {
                roots.push(home.join(".var/app/com.google.Chrome/config/google-chrome"));
            }
            Self::Chromium => {
                roots.push(home.join(".var/app/org.chromium.Chromium/config/chromium"));
            }
            Self::Edge => {
                roots.push(home.join(".var/app/com.microsoft.Edge/config/microsoft-edge"));
            }
            Self::Firefox => {
                roots.push(home.join(".var/app/org.mozilla.firefox/config/mozilla/firefox"));
                roots.push(home.join(".var/app/org.mozilla.firefox/.mozilla/firefox"));
            }
            Self::Opera => {
                roots.push(home.join(".var/app/com.opera.Opera/config/opera"));
            }
            Self::Vivaldi => {
                roots.push(home.join(".var/app/com.vivaldi.Vivaldi/config/vivaldi"));
            }
            Self::None | Self::Safari | Self::Whale => {}
        }
    }

    #[cfg(target_os = "linux")]
    fn add_native_roots(self, home: &Path, roots: &mut Vec<PathBuf>) {
        let config = if *app::DEPLOYMENT_MODE == app::DeploymentMode::Flatpak {
            home.join(".config")
        } else {
            dirs::config_dir().unwrap_or_else(|| home.join(".config"))
        };
        match self {
            Self::Brave => roots.push(config.join("BraveSoftware/Brave-Browser")),
            Self::Chrome => roots.push(config.join("google-chrome")),
            Self::Chromium => roots.push(config.join("chromium")),
            Self::Edge => roots.push(config.join("microsoft-edge")),
            Self::Firefox => {
                roots.push(config.join("mozilla/firefox"));
                roots.push(home.join(".mozilla/firefox"));
            }
            Self::Opera => roots.push(config.join("opera")),
            Self::Vivaldi => roots.push(config.join("vivaldi")),
            Self::Whale => roots.push(config.join("naver-whale")),
            Self::None | Self::Safari => {}
        }
    }

    #[cfg(target_os = "linux")]
    fn add_snap_roots(self, home: &Path, roots: &mut Vec<PathBuf>) {
        match self {
            Self::Chromium => {
                roots.push(home.join("snap/chromium/common/chromium"));
                roots.push(home.join("snap/chromium/current/.config/chromium"));
            }
            Self::Firefox => roots.push(home.join("snap/firefox/common/.mozilla/firefox")),
            Self::Opera => roots.push(home.join("snap/opera/current/.config/opera")),
            Self::Vivaldi => roots.push(home.join("snap/vivaldi/current/.config/vivaldi")),
            Self::Brave | Self::Chrome | Self::Edge | Self::None | Self::Safari | Self::Whale => {}
        }
    }

    fn cookie_roots(self) -> Vec<PathBuf> {
        let mut roots = Vec::new();
        #[cfg(target_os = "linux")]
        if let Some(home) = dirs::home_dir() {
            self.add_native_roots(&home, &mut roots);
            self.add_flatpak_roots(&home, &mut roots);
            self.add_snap_roots(&home, &mut roots);
        }
        #[cfg(target_os = "macos")]
        if self == Self::Firefox
            && let Some(home) = dirs::home_dir()
        {
            roots.push(home.join("Library/Application Support/Firefox"));
        }
        #[cfg(target_os = "windows")]
        if self == Self::Firefox
            && let Some(config) = dirs::config_dir()
        {
            roots.push(config.join("Mozilla/Firefox"));
        }
        roots
    }

    pub fn to_argument_string(&self) -> String {
        let browser = match *self {
            Self::None => "",
            Self::Brave => "brave",
            Self::Chrome => "chrome",
            Self::Chromium => "chromium",
            Self::Edge => "edge",
            Self::Firefox => "firefox",
            Self::Opera => "opera",
            Self::Vivaldi => "vivaldi",
            Self::Whale => "whale",
            Self::Safari => "safari",
        };
        for root in self.cookie_roots() {
            if *self == Self::Firefox
                && let Ok(ini) = Ini::load_from_file_opt(
                    root.join("profiles.ini"),
                    ParseOption {
                        enabled_escape: false,
                        enabled_quote: false,
                        ..Default::default()
                    },
                )
            {
                for priority in [
                    FirefoxProfilePriority::Install,
                    FirefoxProfilePriority::DefaultProfile,
                    FirefoxProfilePriority::OtherProfile,
                ] {
                    for (section, properties) in &ini {
                        let Some(name) = section else {
                            continue;
                        };
                        let is_profile = name
                            .get(..7)
                            .is_some_and(|s| s.eq_ignore_ascii_case("profile"));
                        let candidate = match priority {
                            FirefoxProfilePriority::DefaultProfile => {
                                if is_profile
                                    && properties.get_all("Default").next_back() == Some("1")
                                {
                                    properties.get_all("Path").next_back()
                                } else {
                                    None
                                }
                            }
                            FirefoxProfilePriority::Install => {
                                if name
                                    .get(..7)
                                    .is_some_and(|s| s.eq_ignore_ascii_case("install"))
                                {
                                    properties.get_all("Default").next_back()
                                } else {
                                    None
                                }
                            }
                            FirefoxProfilePriority::OtherProfile => {
                                if is_profile
                                    && properties.get_all("Default").next_back() != Some("1")
                                {
                                    properties.get_all("Path").next_back()
                                } else {
                                    None
                                }
                            }
                        };
                        if let Some(candidate) = candidate.filter(|path| !path.is_empty()) {
                            let path = root.join(candidate);
                            if path.join("cookies.sqlite").is_file() {
                                return format!("{}:{}", browser, path.display());
                            }
                        }
                    }
                }
            }
            if *self != Self::Firefox
                && (root.join("Cookies").is_file()
                    || root.join("Network/Cookies").is_file()
                    || fs::read_dir(&root).is_ok_and(|entries| {
                        entries.flatten().any(|entry| {
                            let path = entry.path();
                            path.join("Cookies").is_file() || path.join("Network/Cookies").is_file()
                        })
                    }))
            {
                return format!("{}:{}", browser, root.display());
            }
        }
        browser.to_owned()
    }
}

impl fmt::Display for Browser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::None => f.write_str(&translation::_g("None")),
            Self::Brave => f.write_str("Brave"),
            Self::Chrome => f.write_str("Chrome"),
            Self::Chromium => f.write_str("Chromium"),
            Self::Edge => f.write_str("Edge"),
            Self::Firefox => f.write_str("Firefox"),
            Self::Opera => f.write_str("Opera"),
            Self::Vivaldi => f.write_str("Vivaldi"),
            Self::Whale => f.write_str("Whale"),
            Self::Safari => f.write_str("Safari"),
        }
    }
}

impl VariantArray for Browser {
    const VARIANTS: &'static [Self] = &[
        Self::None,
        Self::Brave,
        Self::Chrome,
        Self::Chromium,
        Self::Edge,
        Self::Firefox,
        Self::Opera,
        Self::Vivaldi,
        Self::Whale,
        #[cfg(target_os = "macos")]
        Self::Safari,
    ];
}
