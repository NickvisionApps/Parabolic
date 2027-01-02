use crate::dependencies;
use semver::Version;
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
}

pub fn executable_path() -> &'static Path {
    static EXECUTABLE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
        dependencies::find("ffmpeg", dependencies::SearchOption::Global)
            .unwrap_or_else(|| PathBuf::from("ffmpeg"))
    });
    &EXECUTABLE_PATH
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "-version", 2).map_err(Error::from)
}
