use crate::dependencies;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    use_aria: bool,
    max_connections_per_server: i32,
    min_split_size: i32,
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

impl Default for Options {
    fn default() -> Self {
        Self {
            use_aria: false,
            max_connections_per_server: 16,
            min_split_size: 20,
        }
    }
}

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("aria2c", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("aria2c")
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 2).map_err(Error::from)
}
