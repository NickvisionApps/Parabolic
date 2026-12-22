use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    let mut path = dependencies::find("yt-dlp", dependencies::SearchOption::Local);
    if path.exists() {
        return path;
    }
    path = dependencies::find("yt-dlp", dependencies::SearchOption::Global);
    if path.exists() {
        return path;
    }
    PathBuf::from("yt-dlp")
}
