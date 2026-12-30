use crate::{dependencies, process::CancellationToken, update};
use semver::Version;
#[cfg(target_family = "unix")]
use std::os::unix::fs::PermissionsExt;
use std::{
    env, io,
    path::PathBuf,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};
use tempfile::NamedTempFile;

static MARKED_OUTDATED: AtomicBool = AtomicBool::new(false);
static EXECUTABLE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the data directory could not be determined")]
    DataDirectory,
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
    #[error("the archive entry is not a regular file")]
    InvalidArchive,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
    #[error(transparent)]
    Zip(#[from] zip::result::ZipError),
}

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    let latest = update::check_for_updates(
        "denoland",
        "deno",
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        "deno-aarch64-unknown-linux-gnu.zip",
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        "deno-x86_64-unknown-linux-gnu.zip",
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        "deno-aarch64-apple-darwin.zip",
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        "deno-x86_64-apple-darwin.zip",
        #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
        "deno-aarch64-pc-windows-msvc.zip",
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        "deno-x86_64-pc-windows-msvc.zip",
        #[cfg(not(all(
            any(target_os = "linux", target_os = "macos", target_os = "windows"),
            any(target_arch = "aarch64", target_arch = "x86_64")
        )))]
        compile_error!("unsupported platform"),
        false,
        false,
    )?;
    Ok(latest.filter(|update| {
        MARKED_OUTDATED.load(Ordering::Relaxed)
            || version()
                .ok()
                .as_ref()
                .is_none_or(|version| update.version().cmp_precedence(version).is_gt())
    }))
}

pub fn download_update(
    update: &update::Info,
    progress: &update::ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<PathBuf, Error> {
    let directory = dirs::data_dir().ok_or(Error::DataDirectory)?;
    let downloaded = update::download_update(update, &directory, progress, cancellation_token)?;
    let mut archive = zip::ZipArchive::new(downloaded.reopen()?)?;
    let mut executable = archive.by_name(&format!("deno{}", env::consts::EXE_SUFFIX))?;
    if !executable.is_file() {
        return Err(Error::InvalidArchive);
    }
    let mut temporary = NamedTempFile::new_in(&directory)?;
    io::copy(&mut executable, temporary.as_file_mut())?;
    #[cfg(target_family = "unix")]
    temporary
        .as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o755))?;
    temporary.as_file_mut().sync_all()?;
    let destination = directory.join(format!("deno{}", env::consts::EXE_SUFFIX));
    temporary
        .persist(&destination)
        .map_err(|error| error.error)?;
    *EXECUTABLE_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = None;
    MARKED_OUTDATED.store(false, Ordering::Relaxed);
    Ok(destination)
}

pub fn executable_path() -> PathBuf {
    let mut path = EXECUTABLE_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    path.take_if(|path| !path.is_file());
    path.get_or_insert_with(|| {
        let global = dependencies::find("deno", dependencies::SearchOption::Global);
        match dependencies::find("deno", dependencies::SearchOption::Local) {
            Some(local)
                if global.as_ref().is_none_or(|global| {
                    dependencies::version(global, "--version", 1).ok()
                        <= dependencies::version(&local, "--version", 1).ok()
                }) =>
            {
                local
            }
            _ => global.unwrap_or_else(|| PathBuf::from("deno")),
        }
    })
    .clone()
}

pub fn mark_outdated() {
    MARKED_OUTDATED.store(true, Ordering::Relaxed);
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 1).map_err(Error::from)
}
