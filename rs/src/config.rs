use crate::{aria2, update};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Configuration {
    #[serde(alias = "AutomaticallyCheckForUpdates")]
    automatically_check_for_updates: bool,
    #[serde(alias = "CollapseSidebar")]
    collapse_sidebar: bool,
    #[serde(skip)]
    path: PathBuf,
    #[serde(alias = "ShowDisclaimerOnStartup")]
    show_disclaimer_on_startup: bool,
    #[serde(alias = "Theme")]
    theme: Theme,
    #[serde(alias = "WindowGeometry")]
    window_geometry: WindowGeometry,
    #[serde(flatten)]
    aria2_options: aria2::Options,
    #[serde(flatten)]
    update_options: update::Options,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowGeometry {
    #[serde(alias = "Width")]
    width: i32,
    #[serde(alias = "Height")]
    height: i32,
    #[serde(alias = "X")]
    x: i32,
    #[serde(alias = "Y")]
    y: i32,
    #[serde(alias = "IsMaximized")]
    is_maximized: bool,
}

impl Configuration {
    pub fn new(app_name: &str) -> Self {
        let path = dirs::config_dir()
            .unwrap_or_default()
            .join(app_name)
            .join("config.json");
        let json = fs::read_to_string(&path).unwrap_or_default();
        let mut config = serde_json::from_str::<Self>(&json).unwrap_or_default();
        config.path = path;
        config
    }

    pub fn automatically_check_for_updates(&self) -> bool {
        self.automatically_check_for_updates
    }

    pub fn set_automatically_check_for_updates(&mut self, value: bool) {
        self.automatically_check_for_updates = value;
    }

    pub fn collapse_sidebar(&self) -> bool {
        self.collapse_sidebar
    }

    pub fn set_collapse_sidebar(&mut self, value: bool) {
        self.collapse_sidebar = value;
    }

    pub fn show_disclaimer_on_startup(&self) -> bool {
        self.show_disclaimer_on_startup
    }

    pub fn set_show_disclaimer_on_startup(&mut self, value: bool) {
        self.show_disclaimer_on_startup = value;
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn window_geometry(&self) -> &WindowGeometry {
        &self.window_geometry
    }

    pub fn set_window_geometry(&mut self, geometry: WindowGeometry) {
        self.window_geometry = geometry;
    }

    pub fn aria2_options(&self) -> &aria2::Options {
        &self.aria2_options
    }

    pub fn set_aria2_options(&mut self, options: aria2::Options) {
        self.aria2_options = options;
    }

    pub fn update_options(&self) -> &update::Options {
        &self.update_options
    }

    pub fn set_update_options(&mut self, options: update::Options) {
        self.update_options = options;
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(&self.path, json)?;
        Ok(())
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            automatically_check_for_updates: true,
            collapse_sidebar: false,
            path: PathBuf::from_str("config.json").unwrap_or_default(),
            show_disclaimer_on_startup: true,
            theme: Theme::System,
            window_geometry: WindowGeometry::default(),
            aria2_options: aria2::Options::default(),
            update_options: update::Options::default(),
        }
    }
}

impl WindowGeometry {
    pub fn new(width: i32, height: i32, is_maximized: bool) -> Self {
        Self {
            width,
            height,
            x: 10,
            y: 10,
            is_maximized,
        }
    }

    pub fn with_position(width: i32, height: i32, x: i32, y: i32, is_maximized: bool) -> Self {
        Self {
            width,
            height,
            x,
            y,
            is_maximized,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn set_width(&mut self, width: i32) {
        self.width = width;
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn set_height(&mut self, height: i32) {
        self.height = height;
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            x: 10,
            y: 10,
            is_maximized: false,
        }
    }
}

impl PartialEq for WindowGeometry {
    fn eq(&self, other: &Self) -> bool {
        self.is_maximized == other.is_maximized
            && (self.is_maximized
                || (self.width == other.width
                    && self.height == other.height
                    && self.x == other.x
                    && self.y == other.y))
    }
}

impl Eq for WindowGeometry {}
