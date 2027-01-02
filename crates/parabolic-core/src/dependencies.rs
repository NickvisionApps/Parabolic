use crate::process;
use parabolic_macros::HumanError;
use semver::Version;
#[cfg(target_family = "unix")]
use std::os::unix::fs::PermissionsExt;
use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::ExitStatus,
    string::FromUtf8Error,
};
use tempfile::{Builder, NamedTempFile};

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "DEP")]
pub enum Error {
    #[error("the executable exited unsuccessfully: {0}")]
    #[human(code = 1, description = translation::_g("A tool the app needs stopped with an error."))]
    Failed(ExitStatus),
    #[error("the version is invalid: {0}")]
    #[human(code = 2, description = translation::_g("A tool the app needs reported an unreadable version."))]
    InvalidVersion(String),
    #[error("the executable did not report a version")]
    #[human(code = 3, description = translation::_g("A tool the app needs did not report its version."))]
    MissingVersion,
    #[error(transparent)]
    Process(#[from] process::Error),
    #[error(transparent)]
    Utf8(#[from] FromUtf8Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOption {
    App,
    Global,
    Local,
    System,
}

pub fn find(name: &str, option: SearchOption) -> Option<PathBuf> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    let mut candidates = Vec::new();
    if matches!(option, SearchOption::Global | SearchOption::App)
        && let Some(dir) = env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf))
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

pub fn find_newest<V: PartialOrd>(name: &str, version: impl Fn(&Path) -> V) -> PathBuf {
    let global = find(name, SearchOption::Global);
    match find(name, SearchOption::Local) {
        Some(local)
            if global
                .as_ref()
                .is_none_or(|global| version(global) <= version(&local)) =>
        {
            local
        }
        _ => global.unwrap_or_else(|| PathBuf::from(name)),
    }
}

pub fn install(file: NamedTempFile, directory: &Path, name: &str) -> Result<PathBuf, io::Error> {
    #[cfg(target_family = "unix")]
    file.as_file()
        .set_permissions(fs::Permissions::from_mode(0o755))?;
    file.as_file().sync_all()?;
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    let destination = directory.join(&name);
    if !cfg!(target_os = "windows") || !destination.is_file() {
        file.persist(&destination).map_err(|error| error.error)?;
    } else {
        let prefix = format!("{name}.");
        for entry in fs::read_dir(directory)?.flatten() {
            let file_name = entry.file_name();
            if file_name.to_string_lossy().starts_with(&prefix)
                && file_name.to_string_lossy().ends_with(".old")
            {
                fs::remove_file(entry.path()).ok();
            }
        }
        let old = Builder::new()
            .prefix(&prefix)
            .suffix(".old")
            .tempfile_in(directory)?
            .into_temp_path();
        fs::rename(&destination, &old)?;
        if let Err(error) = file.persist(&destination) {
            fs::rename(&old, &destination).ok();
            return Err(error.error);
        }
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
        .map_err(|_error| Error::InvalidVersion(value.to_owned()))?;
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
    .map_err(|_error| Error::InvalidVersion(value.to_owned()))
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
