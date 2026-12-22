use crate::dependencies;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(alias = "UseAria")]
    use_aria: bool,
    #[serde(
        rename = "ariaMaxConnectionsPerServer",
        alias = "AriaMaxConnectionsPerServer"
    )]
    max_connections_per_server: i32,
    #[serde(rename = "ariaMinSplitSize", alias = "AriaMinSplitSize")]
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
        self.max_connections_per_server = if !(1..=16).contains(&value) {
            16
        } else {
            value
        };
    }

    pub fn min_split_size(&self) -> i32 {
        self.min_split_size
    }

    pub fn set_min_split_size(&mut self, value: i32) {
        self.min_split_size = if !(1..=1024).contains(&value) {
            20
        } else {
            value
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
    let path = dependencies::find("aria2c", dependencies::SearchOption::Global);
    if path.exists() {
        return path;
    }
    PathBuf::from("aria2c")
}
