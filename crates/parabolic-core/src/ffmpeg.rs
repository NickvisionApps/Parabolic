use crate::dependencies;
use semver::Version;
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub fn executable_path() -> &'static Path {
    static EXECUTABLE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
        dependencies::find("ffmpeg", dependencies::SearchOption::Global)
            .unwrap_or_else(|| PathBuf::from("ffmpeg"))
    });
    &EXECUTABLE_PATH
}

pub fn version() -> Result<Version, dependencies::Error> {
    dependencies::version(executable_path(), "-version", 2)
}
