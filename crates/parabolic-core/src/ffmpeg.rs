use crate::dependencies;
use semver::Version;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
}

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("ffmpeg", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("ffmpeg")
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "-version", 2).map_err(Error::from)
}
