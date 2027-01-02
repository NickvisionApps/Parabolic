use crate::{config::Configure, translation};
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

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    geometry: WindowGeometry,
    theme: Theme,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowGeometry {
    height: i32,
    is_maximized: bool,
    width: i32,
    x: i32,
    y: i32,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Light => f.write_str(&translation::_g("Light")),
            Self::Dark => f.write_str(&translation::_g("Dark")),
            Self::System => f.write_str(&translation::_g("System")),
        }
    }
}

impl Options {
    pub const fn geometry(&self) -> &WindowGeometry {
        &self.geometry
    }

    pub fn set_geometry(&mut self, value: WindowGeometry) {
        if self.geometry == value {
            return;
        }
        self.geometry = value;
    }

    pub const fn theme(&self) -> Theme {
        self.theme
    }

    pub const fn set_theme(&mut self, value: Theme) {
        self.theme = value;
    }
}

impl Configure for Options {
    const KEY: &str = "window_options";
}

impl WindowGeometry {
    pub fn new(width: i32, height: i32, is_maximized: bool) -> Self {
        Self {
            height,
            is_maximized,
            width,
            ..Self::default()
        }
    }

    pub const fn with_position(
        width: i32,
        height: i32,
        x: i32,
        y: i32,
        is_maximized: bool,
    ) -> Self {
        Self {
            height,
            is_maximized,
            width,
            x,
            y,
        }
    }

    pub const fn height(&self) -> i32 {
        self.height
    }

    pub const fn set_height(&mut self, height: i32) {
        self.height = height;
    }

    pub const fn is_maximized(&self) -> bool {
        self.is_maximized
    }

    pub const fn set_is_maximized(&mut self, is_maximized: bool) {
        self.is_maximized = is_maximized;
    }

    pub const fn width(&self) -> i32 {
        self.width
    }

    pub const fn set_width(&mut self, width: i32) {
        self.width = width;
    }

    pub const fn x(&self) -> i32 {
        self.x
    }

    pub const fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub const fn y(&self) -> i32 {
        self.y
    }

    pub const fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            height: 600,
            is_maximized: false,
            width: 800,
            x: 10,
            y: 10,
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
