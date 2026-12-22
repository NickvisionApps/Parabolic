use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Local) {
        return path;
    }
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("yt-dlp")
}
