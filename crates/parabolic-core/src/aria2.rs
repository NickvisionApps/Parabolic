use crate::{config::Configure, dependencies};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    use_aria: bool,
    max_connections_per_server: i32,
    min_split_size: i32,
}

#[derive(Debug)]
pub struct Progress {
    downloaded_bytes: f64,
    eta: f64,
    speed: f64,
    total_bytes: f64,
}

impl Options {
    pub fn use_aria(&self) -> bool {
        self.use_aria
    }

    pub fn set_use_aria(&mut self, value: bool) {
        self.use_aria = value;
    }

    pub fn max_connections_per_server(&self) -> i32 {
        self.max_connections_per_server
    }

    pub fn set_max_connections_per_server(&mut self, value: i32) {
        self.max_connections_per_server = if (1..=16).contains(&value) { value } else { 16 };
    }

    pub fn min_split_size(&self) -> i32 {
        self.min_split_size
    }

    pub fn set_min_split_size(&mut self, value: i32) {
        self.min_split_size = if (1..=1024).contains(&value) {
            value
        } else {
            20
        };
    }
}

impl Configure for Options {
    const KEY: &str = "aria2_options";
}

impl Default for Options {
    fn default() -> Self {
        Self {
            use_aria: false,
            max_connections_per_server: 16,
            min_split_size: 20,
        }
    }
}

impl Progress {
    pub fn from_line(line: &str) -> Option<Self> {
        if !line.starts_with("[#") {
            return None;
        }
        line.rsplit('\r').find_map(|candidate| {
            let fields: Vec<&str> = candidate.split_whitespace().collect();
            if fields.len() != 5 {
                return None;
            }
            let (downloaded, total) = fields[1].split_once('/')?;
            if downloaded.is_empty() || total.is_empty() {
                return None;
            }
            let mut eta = 0;
            let mut number = 0;
            for c in fields[4].strip_prefix("ETA:").unwrap_or_default().chars() {
                if let Some(digit) = c.to_digit(10) {
                    number = number * 10 + u64::from(digit);
                } else {
                    eta += number
                        * match c {
                            'h' => 3600,
                            'm' => 60,
                            's' => 1,
                            _ => 0,
                        };
                    number = 0;
                }
            }
            Some(Self {
                downloaded_bytes: parse_size(downloaded),
                eta: eta as f64,
                speed: fields[3]
                    .strip_prefix("DL:")
                    .map(parse_size)
                    .unwrap_or_default(),
                total_bytes: parse_size(total),
            })
        })
    }

    pub fn downloaded_bytes(&self) -> f64 {
        self.downloaded_bytes
    }

    pub fn eta(&self) -> f64 {
        self.eta
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn total_bytes(&self) -> f64 {
        self.total_bytes
    }
}

pub fn executable_path() -> &'static Path {
    static EXECUTABLE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
        dependencies::find("aria2c", dependencies::SearchOption::Global)
            .unwrap_or_else(|| PathBuf::from("aria2c"))
    });
    &EXECUTABLE_PATH
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 2).map_err(Error::from)
}

fn parse_size(value: &str) -> f64 {
    [
        ("GiB", 1024.0 * 1024.0 * 1024.0),
        ("MiB", 1024.0 * 1024.0),
        ("KiB", 1024.0),
        ("B", 1.0),
    ]
    .into_iter()
    .find_map(|(unit, multiplier)| {
        value
            .split_once(unit)
            .map(|(number, _)| number.parse::<f64>().unwrap_or_default() * multiplier)
    })
    .unwrap_or_default()
}
