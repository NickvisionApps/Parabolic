use crate::process;
use semver::Version;
use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::ExitStatus,
    string::FromUtf8Error,
};
use tempfile::{Builder, NamedTempFile};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the executable exited unsuccessfully: {0}")]
    Failed(ExitStatus),
    #[error("the version is invalid: {0}")]
    InvalidVersion(String),
    #[error("the executable did not report a version")]
    MissingVersion,
    #[error(transparent)]
    Process(#[from] process::Error),
    #[error(transparent)]
    Utf8(#[from] FromUtf8Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOption {
    Global,
    App,
    System,
    Local,
}

pub fn find(name: &str, option: SearchOption) -> Option<PathBuf> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    let mut candidates = Vec::new();
    if matches!(option, SearchOption::Global | SearchOption::App)
        && let Some(dir) = env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.to_path_buf()))
    {
        candidates.push(dir.join(&name));
    }
    if matches!(option, SearchOption::Global | SearchOption::System)
        && let Some(path) = env::var_os("PATH")
    {
        candidates.extend(env::split_paths(&path).map(|dir| dir.join(&name)));
    }
    if option == SearchOption::Local
        && let Some(dir) = dirs::data_dir()
    {
        candidates.push(dir.join(&name));
    }
    candidates.into_iter().find(|candidate| candidate.is_file())
}

pub fn install(file: NamedTempFile, directory: &Path, name: &str) -> Result<PathBuf, io::Error> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    let destination = directory.join(&name);
    if !cfg!(target_os = "windows") || !destination.is_file() {
        file.persist(&destination).map_err(|error| error.error)?;
        return Ok(destination);
    }
    let prefix = format!("{name}.");
    for entry in fs::read_dir(directory)?.flatten() {
        let file_name = entry.file_name();
        if file_name.to_string_lossy().starts_with(&prefix)
            && file_name.to_string_lossy().ends_with(".old")
        {
            let _ = fs::remove_file(entry.path());
        }
    }
    let old = Builder::new()
        .prefix(&prefix)
        .suffix(".old")
        .tempfile_in(directory)?
        .into_temp_path();
    fs::rename(&destination, &old)?;
    if let Err(error) = file.persist(&destination) {
        let _ = fs::rename(&old, &destination);
        return Err(error.error);
    }
    Ok(destination)
}

pub fn parse_version(value: &str) -> Result<Version, Error> {
    let value = value.trim().trim_start_matches(['v', 'V', 'n', 'N', '-']);
    if let Ok(version) = Version::parse(value) {
        return Ok(version);
    }
    let (core, rest) = value.split_at(value.find(['-', '+']).unwrap_or(value.len()));
    let mut numbers = core
        .split('.')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Error::InvalidVersion(value.to_owned()))?;
    if numbers.len() > 4 {
        return Err(Error::InvalidVersion(value.to_owned()));
    }
    let revision = numbers.get(3).copied();
    numbers.resize(3, 0);
    let rest = match (revision, rest.strip_prefix('-')) {
        (Some(revision), Some(suffix)) => format!("-{revision}.{suffix}"),
        (Some(revision), None) => format!("-{revision}{rest}"),
        (None, _) => rest.to_owned(),
    };
    Version::parse(&format!(
        "{}.{}.{}{rest}",
        numbers[0], numbers[1], numbers[2]
    ))
    .map_err(|_| Error::InvalidVersion(value.to_owned()))
}

pub fn version(path: impl AsRef<OsStr>, argument: &str, word: usize) -> Result<Version, Error> {
    let output = process::run(
        path,
        [argument],
        None,
        &process::CancellationToken::default(),
    )?;
    if !output.status.success() {
        return Err(Error::Failed(output.status));
    }
    parse_version(
        String::from_utf8(output.stdout)?
            .split_whitespace()
            .nth(word)
            .ok_or(Error::MissingVersion)?,
    )
}
