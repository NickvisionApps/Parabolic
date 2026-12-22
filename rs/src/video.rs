use crate::translation;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt, str::FromStr};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Codec {
    #[default]
    Any,
    H265,
    Vp9,
    Av01,
    H264,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid height: {0}")]
    InvalidHeight(String),
    #[error("invalid resolution format: {0}")]
    InvalidResolution(String),
    #[error("invalid width: {0}")]
    InvalidWidth(String),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum FrameRate {
    #[default]
    Any,
    Fps24,
    Fps30,
    Fps60,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Resolution {
    #[serde(alias = "Height")]
    height: i32,
    #[serde(alias = "Width")]
    width: i32,
}

impl fmt::Display for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Codec::Any => "Any",
            Codec::H265 => "H.265",
            Codec::Vp9 => "VP9",
            Codec::Av01 => "AV1",
            Codec::H264 => "H.264",
        })
    }
}

impl FrameRate {
    pub fn to_translated_string(&self, translator: &translation::Translator) -> String {
        match self {
            FrameRate::Any => translator._g("Any").to_owned(),
            FrameRate::Fps24 => translator._f("{} FPS", &[&24]),
            FrameRate::Fps30 => translator._f("{} FPS", &[&30]),
            FrameRate::Fps60 => translator._f("{} FPS", &[&60]),
        }
    }
}

impl Resolution {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            height: cmp::min(width, height),
            width: cmp::max(width, height),
        }
    }

    pub fn best() -> Self {
        Self {
            height: i32::MAX,
            width: i32::MAX,
        }
    }

    pub fn worst() -> Self {
        Self {
            height: -1,
            width: -1,
        }
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn to_translated_string(&self, translator: &translation::Translator) -> String {
        if *self == Self::best() {
            translator._g("Best").to_owned()
        } else if *self == Self::worst() {
            translator._g("Worst").to_owned()
        } else {
            translator._fp("Resolution", "{}x{}", &[&self.width, &self.height])
        }
    }

    pub fn width(&self) -> i32 {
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
            write!(f, "Best")
        } else if *self == Self::worst() {
            write!(f, "Worst")
        } else {
            write!(f, "{}x{}", self.width, self.height)
        }
    }
}

impl FromStr for Resolution {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "Best" {
            Ok(Self::best())
        } else if s == "Worst" {
            Ok(Self::worst())
        } else {
            let parts: Vec<&str> = s.split('x').collect();
            if parts.len() != 2 {
                return Err(Error::InvalidResolution(s.to_owned()));
            }
            let width = parts[0]
                .parse::<i32>()
                .map_err(|_| Error::InvalidWidth(parts[0].to_owned()))?;
            let height = parts[1]
                .parse::<i32>()
                .map_err(|_| Error::InvalidHeight(parts[1].to_owned()))?;
            Ok(Self::new(width, height))
        }
    }
}

impl Ord for Resolution {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        self.width
            .cmp(&other.width)
            .then(self.height.cmp(&other.height))
    }
}

impl PartialOrd for Resolution {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}
