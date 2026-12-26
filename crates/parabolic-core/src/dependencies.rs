#[cfg(target_os = "windows")]
use process_wrap::std::CreationFlags;
#[cfg(target_os = "linux")]
use process_wrap::std::PropagateThreadDeath;
use process_wrap::std::{CommandWrap, KillOnDrop};
use semver::Version;
use std::{
    env, io,
    path::PathBuf,
    process::{ExitStatus, Stdio},
    string::FromUtf8Error,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the executable exited unsuccessfully: {0}")]
    Failed(ExitStatus),
    #[error("the version is invalid: {0}")]
    InvalidVersion(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the executable did not report a version")]
    MissingVersion,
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

pub fn parse_version(value: &str) -> Result<Version, Error> {
    let value = value.trim().trim_start_matches(['v', 'V', 'n']);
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

pub fn version(path: PathBuf, argument: &str, word: usize) -> Result<Version, Error> {
    let mut command = CommandWrap::with_new(path, |command| {
        command
            .arg(argument)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    });
    command.wrap(KillOnDrop);
    #[cfg(target_os = "linux")]
    command.wrap(PropagateThreadDeath::default());
    #[cfg(target_os = "windows")]
    command.wrap(CreationFlags(CREATE_NO_WINDOW.0));
    let output = command.spawn()?.wait_with_output()?;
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
