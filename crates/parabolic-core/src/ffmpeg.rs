use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("ffmpeg", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("ffmpeg")
}
