use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    let path = dependencies::find("ffmpeg", dependencies::SearchOption::Global);
    if path.exists() {
        return path;
    }
    PathBuf::from("ffmpeg")
}
