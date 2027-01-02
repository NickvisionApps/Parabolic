use crate::translation;
use parabolic_macros::HumanError;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt, str::FromStr};
use strum::VariantArray;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray)]
#[repr(u8)]
pub enum Codec {
    Any,
    H265,
    Vp9,
    Av01,
    H264,
}

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "VID")]
pub enum Error {
    #[error("invalid height: {0}")]
    #[human(code = 1, description = translation::_g("A video height is not valid."))]
    InvalidHeight(String),
    #[error("invalid resolution format: {0}")]
    #[human(code = 2, description = translation::_g("A video resolution is not valid."))]
    InvalidResolution(String),
    #[error("invalid width: {0}")]
    #[human(code = 3, description = translation::_g("A video width is not valid."))]
    InvalidWidth(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray)]
#[repr(u8)]
pub enum FrameRate {
    Any,
    Fps24,
    Fps30,
    Fps60,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Resolution {
    height: i32,
    width: i32,
}

impl fmt::Display for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Any => f.write_str(&translation::_g("Any")),
            Self::H265 => f.write_str("H.265"),
            Self::Vp9 => f.write_str("VP9"),
            Self::Av01 => f.write_str("AV1"),
            Self::H264 => f.write_str("H.264"),
        }
    }
}

impl fmt::Display for FrameRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match *self {
            Self::Any => translation::_g("Any"),
            Self::Fps24 => translation::_f("{0} FPS", &[&24]),
            Self::Fps30 => translation::_f("{0} FPS", &[&30]),
            Self::Fps60 => translation::_f("{0} FPS", &[&60]),
        })
    }
}

impl Resolution {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            height: cmp::min(width, height),
            width: cmp::max(width, height),
        }
    }

    pub const fn best() -> Self {
        Self {
            height: i32::MAX,
            width: i32::MAX,
        }
    }

    pub const fn worst() -> Self {
        Self {
            height: -1,
            width: -1,
        }
    }

    pub const fn height(&self) -> i32 {
        self.height
    }

    pub const fn width(&self) -> i32 {
        self.width
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self::best()
    }
}

impl fmt::Display for Resolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self == Self::best() {
            f.write_str(&translation::_g("Best"))
        } else if *self == Self::worst() {
            f.write_str(&translation::_g("Worst"))
        } else if self.width == 0 {
            write!(f, "{}p", self.height)
        } else {
            write!(f, "{}x{}", self.width, self.height)
        }
    }
}

impl FromStr for Resolution {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "Best" || s == translation::_g("Best") {
            Ok(Self::best())
        } else if s == "Worst" || s == translation::_g("Worst") {
            Ok(Self::worst())
        } else if let Some(height) = s.strip_suffix('p') {
            Ok(Self {
                height: height
                    .parse()
                    .map_err(|_error| Error::InvalidHeight(height.to_owned()))?,
                width: 0,
            })
        } else {
            let parts: Vec<&str> = s.split('x').collect();
            if parts.len() != 2 {
                return Err(Error::InvalidResolution(s.to_owned()));
            }
            let width = parts[0]
                .parse()
                .map_err(|_error| Error::InvalidWidth(parts[0].to_owned()))?;
            let height = parts[1]
                .parse()
                .map_err(|_error| Error::InvalidHeight(parts[1].to_owned()))?;
            Ok(Self::new(width, height))
        }
    }
}

impl Ord for Resolution {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        self.height
            .cmp(&other.height)
            .then(self.width.cmp(&other.width))
    }
}

impl PartialOrd for Resolution {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}
