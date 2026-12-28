use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fmt;
use strum::VariantArray;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray,
)]
#[repr(u8)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    collapse_sidebar: bool,
    geometry: WindowGeometry,
    show_disclaimer_on_startup: bool,
    theme: Theme,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowGeometry {
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    is_maximized: bool,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Theme::Light => f.write_str(&translation::_g("Light")),
            Theme::Dark => f.write_str(&translation::_g("Dark")),
            Theme::System => f.write_str(&translation::_g("System")),
        }
    }
}

impl Options {
    pub fn collapse_sidebar(&self) -> bool {
        self.collapse_sidebar
    }

    pub fn set_collapse_sidebar(&mut self, value: bool) {
        self.collapse_sidebar = value;
    }

    pub fn geometry(&self) -> &WindowGeometry {
        &self.geometry
    }

    pub fn set_geometry(&mut self, value: WindowGeometry) {
        if self.geometry == value {
            return;
        }
        self.geometry = value;
    }

    pub fn show_disclaimer_on_startup(&self) -> bool {
        self.show_disclaimer_on_startup
    }

    pub fn set_show_disclaimer_on_startup(&mut self, value: bool) {
        self.show_disclaimer_on_startup = value;
    }

    pub fn theme(&self) -> Theme {
        self.theme
    }

    pub fn set_theme(&mut self, value: Theme) {
        self.theme = value;
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            collapse_sidebar: false,
            geometry: WindowGeometry::default(),
            show_disclaimer_on_startup: true,
            theme: Theme::default(),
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

    pub fn is_maximized(&self) -> bool {
        self.is_maximized
    }

    pub fn set_is_maximized(&mut self, is_maximized: bool) {
        self.is_maximized = is_maximized;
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

impl Eq for WindowGeometry {}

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
