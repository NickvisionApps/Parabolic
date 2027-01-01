#[cfg(target_os = "linux")]
use crate::app;
use crate::translation;
use ini::{Ini, ParseOption};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{
    fmt, fs,
    path::{Path, PathBuf},
};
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
    fn add_flatpak_roots(&self, home: &Path, roots: &mut Vec<PathBuf>) {
        match self {
            Browser::Brave => {
                roots.push(
                    home.join(".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser"),
                );
            }
            Browser::Chrome => {
                roots.push(home.join(".var/app/com.google.Chrome/config/google-chrome"));
            }
            Browser::Chromium => {
                roots.push(home.join(".var/app/org.chromium.Chromium/config/chromium"));
            }
            Browser::Edge => {
                roots.push(home.join(".var/app/com.microsoft.Edge/config/microsoft-edge"));
            }
            Browser::Firefox => {
                roots.push(home.join(".var/app/org.mozilla.firefox/config/mozilla/firefox"));
                roots.push(home.join(".var/app/org.mozilla.firefox/.mozilla/firefox"));
            }
            Browser::Opera => {
                roots.push(home.join(".var/app/com.opera.Opera/config/opera"));
            }
            Browser::Vivaldi => {
                roots.push(home.join(".var/app/com.vivaldi.Vivaldi/config/vivaldi"));
            }
            _ => {}
        }
    }

    #[cfg(target_os = "linux")]
    fn add_native_roots(&self, home: &Path, roots: &mut Vec<PathBuf>) {
        let config = if *app::DEPLOYMENT_MODE == app::DeploymentMode::Flatpak {
            home.join(".config")
        } else {
            dirs::config_dir().unwrap_or_else(|| home.join(".config"))
        };
        match self {
            Browser::None => {}
            Browser::Brave => roots.push(config.join("BraveSoftware/Brave-Browser")),
            Browser::Chrome => roots.push(config.join("google-chrome")),
            Browser::Chromium => roots.push(config.join("chromium")),
            Browser::Edge => roots.push(config.join("microsoft-edge")),
            Browser::Firefox => {
                roots.push(config.join("mozilla/firefox"));
                roots.push(home.join(".mozilla/firefox"));
            }
            Browser::Opera => roots.push(config.join("opera")),
            Browser::Vivaldi => roots.push(config.join("vivaldi")),
            Browser::Whale => roots.push(config.join("naver-whale")),
            Browser::Safari => {}
        }
    }

    #[cfg(target_os = "linux")]
    fn add_snap_roots(&self, home: &Path, roots: &mut Vec<PathBuf>) {
        match self {
            Browser::Chromium => {
                roots.push(home.join("snap/chromium/common/chromium"));
                roots.push(home.join("snap/chromium/current/.config/chromium"));
            }
            Browser::Firefox => roots.push(home.join("snap/firefox/common/.mozilla/firefox")),
            Browser::Opera => roots.push(home.join("snap/opera/current/.config/opera")),
            Browser::Vivaldi => roots.push(home.join("snap/vivaldi/current/.config/vivaldi")),
            _ => {}
        }
    }

    fn cookie_roots(&self) -> Vec<PathBuf> {
        let mut roots = Vec::new();
        #[cfg(target_os = "linux")]
        if let Some(home) = dirs::home_dir() {
            self.add_native_roots(&home, &mut roots);
            self.add_flatpak_roots(&home, &mut roots);
            self.add_snap_roots(&home, &mut roots);
        }
        #[cfg(target_os = "macos")]
        if *self == Browser::Firefox
            && let Some(home) = dirs::home_dir()
        {
            roots.push(home.join("Library/Application Support/Firefox"));
        }
        #[cfg(target_os = "windows")]
        if *self == Browser::Firefox
            && let Some(config) = dirs::config_dir()
        {
            roots.push(config.join("Mozilla/Firefox"));
        }
        roots
    }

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
            Browser::Safari => "safari",
        };
        for root in self.cookie_roots() {
            if *self == Browser::Firefox {
                if let Some(path) = firefox_profile_path(&root) {
                    return format!("{}:{}", browser, path.display());
                }
            } else if root.join("Cookies").is_file()
                || root.join("Network/Cookies").is_file()
                || fs::read_dir(&root).is_ok_and(|entries| {
                    entries.flatten().any(|entry| {
                        let path = entry.path();
                        path.join("Cookies").is_file() || path.join("Network/Cookies").is_file()
                    })
                })
            {
                return format!("{}:{}", browser, root.display());
            }
        }
        browser.to_owned()
    }
}

impl fmt::Display for Browser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Browser::None => f.write_str(&translation::_g("None")),
            Browser::Brave => f.write_str("Brave"),
            Browser::Chrome => f.write_str("Chrome"),
            Browser::Chromium => f.write_str("Chromium"),
            Browser::Edge => f.write_str("Edge"),
            Browser::Firefox => f.write_str("Firefox"),
            Browser::Opera => f.write_str("Opera"),
            Browser::Vivaldi => f.write_str("Vivaldi"),
            Browser::Whale => f.write_str("Whale"),
            Browser::Safari => f.write_str("Safari"),
        }
    }
}

impl VariantArray for Browser {
    const VARIANTS: &'static [Self] = &[
        Browser::None,
        Browser::Brave,
        Browser::Chrome,
        Browser::Chromium,
        Browser::Edge,
        Browser::Firefox,
        Browser::Opera,
        Browser::Vivaldi,
        Browser::Whale,
        #[cfg(target_os = "macos")]
        Browser::Safari,
    ];
}

fn firefox_profile_path(root: &Path) -> Option<PathBuf> {
    let ini = Ini::load_from_file_opt(
        root.join("profiles.ini"),
        ParseOption {
            enabled_escape: false,
            enabled_quote: false,
            ..Default::default()
        },
    )
    .ok()?;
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
                FirefoxProfilePriority::DefaultProfile
                    if is_profile && properties.get_all("Default").next_back() == Some("1") =>
                {
                    properties.get_all("Path").next_back()
                }
                FirefoxProfilePriority::Install
                    if name
                        .get(..7)
                        .is_some_and(|s| s.eq_ignore_ascii_case("install")) =>
                {
                    properties.get_all("Default").next_back()
                }
                FirefoxProfilePriority::OtherProfile
                    if is_profile && properties.get_all("Default").next_back() != Some("1") =>
                {
                    properties.get_all("Path").next_back()
                }
                _ => None,
            };
            if let Some(candidate) = candidate.filter(|path| !path.is_empty()) {
                let path = root.join(candidate);
                if path.join("cookies.sqlite").is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}
