use crate::translation::Translator;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{cmp, fmt, str::FromStr};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Codec {
    #[default]
    Any,
    H265,
    Vp9,
    Av01,
    H264,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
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
    #[serde(alias = "Width")]
    width: i32,
    #[serde(alias = "Height")]
    height: i32,
}

impl Resolution {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width: cmp::max(width, height),
            height: cmp::min(width, height),
        }
    }

    pub fn best() -> Self {
        Self {
            width: i32::MAX,
            height: i32::MAX,
        }
    }

    pub fn worst() -> Self {
        Self {
            width: -1,
            height: -1,
        }
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn to_translated_string(&self, translator: &Translator) -> String {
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
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "Best" {
            Ok(Self::best())
        } else if s == "Worst" {
            Ok(Self::worst())
        } else {
            let parts: Vec<&str> = s.split('x').collect();
            if parts.len() != 2 {
                return Err(format!("invalid resolution format: {}", s));
            }
            let width = parts[0]
                .parse::<i32>()
                .map_err(|_| format!("invalid width: {}", parts[0]))?;
            let height = parts[1]
                .parse::<i32>()
                .map_err(|_| format!("invalid height: {}", parts[1]))?;
            Ok(Self::new(width, height))
        }
    }
}

impl Ord for Resolution {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        if self.width == other.width {
            self.height.cmp(&other.height)
        } else {
            self.width.cmp(&other.width)
        }
    }
}

impl PartialOrd for Resolution {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}
