use crate::{app, config, deno, dependencies, ffmpeg, keyring, update};
use semver::Version;
#[cfg(target_family = "unix")]
use std::os::unix::fs::PermissionsExt;
use std::{
    env,
    ffi::{OsStr, OsString},
    io, mem,
    path::PathBuf,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("the data directory could not be determined")]
    DataDirectory,
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
}

pub fn arguments(
    url: impl Into<OsString>,
    credential: Option<&keyring::Credential>,
    additional: Vec<OsString>,
    user_arguments: &str,
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        url.into(),
        "--ignore-config".into(),
        "--no-warnings".into(),
        "--ffmpeg-location".into(),
        ffmpeg::executable_path().into(),
        "--js-runtimes".into(),
        OsString::from_iter([OsStr::new("deno:"), deno::executable_path().as_os_str()]),
    ];
    if let Some(plugins) = env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent().map(|directory| match *app::DEPLOYMENT_MODE {
                app::DeploymentMode::AppImage | app::DeploymentMode::Flatpak => directory
                    .join("..")
                    .join("share")
                    .join(app::ID)
                    .join("plugins"),
                app::DeploymentMode::Local | app::DeploymentMode::Wsl => directory.join("plugins"),
                app::DeploymentMode::MacOsBundle => {
                    directory.join("..").join("Resources").join("plugins")
                }
            })
        })
        .filter(|plugins| plugins.exists())
    {
        arguments.push("--plugin-dir".into());
        arguments.push(plugins.into_os_string());
    }
    arguments.extend(additional);
    if let Some(credential) = credential
        && !credential.password().is_empty()
    {
        if credential.username().is_empty() {
            arguments.push("--video-password".into());
            arguments.push(credential.password().into());
        } else {
            arguments.push("--username".into());
            arguments.push(credential.username().into());
            arguments.push("--password".into());
            arguments.push(credential.password().into());
        }
    }
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for c in user_arguments.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
            has_token = true;
        } else if !in_quotes && matches!(c, ' ' | '\t'..='\r') {
            if has_token {
                arguments.push(mem::take(&mut current).into());
                has_token = false;
            }
        } else {
            current.push(c);
            has_token = true;
        }
    }
    if has_token {
        arguments.push(current.into());
    }
    arguments
}

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    let mut latest: Option<update::Info> = None;
    if config::update_options()?.allow_preview_updates() {
        latest = update::check_for_updates(
            "yt-dlp",
            "yt-dlp-nightly-builds",
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            "yt-dlp_linux_aarch64",
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            "yt-dlp_linux",
            #[cfg(all(
                target_os = "macos",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            "yt-dlp_macos",
            #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
            "yt-dlp_arm64.exe",
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            "yt-dlp.exe",
            #[cfg(not(all(
                any(target_os = "linux", target_os = "macos", target_os = "windows"),
                any(target_arch = "aarch64", target_arch = "x86_64")
            )))]
            compile_error!("unsupported platform"),
            false,
            true,
        )?;
    }
    if latest.is_none() {
        latest = update::check_for_updates(
            "yt-dlp",
            "yt-dlp",
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            "yt-dlp_linux_aarch64",
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            "yt-dlp_linux",
            #[cfg(all(
                target_os = "macos",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            "yt-dlp_macos",
            #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
            "yt-dlp_arm64.exe",
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            "yt-dlp.exe",
            #[cfg(not(all(
                any(target_os = "linux", target_os = "macos", target_os = "windows"),
                any(target_arch = "aarch64", target_arch = "x86_64")
            )))]
            compile_error!("unsupported platform"),
            false,
            false,
        )?;
    }
    Ok(latest.filter(|update| {
        version()
            .ok()
            .as_ref()
            .is_none_or(|version| update.version().cmp_precedence(version).is_gt())
    }))
}

pub fn download_update(
    update: &update::Info,
    progress: &update::ProgressCallback,
) -> Result<PathBuf, Error> {
    let directory = dirs::data_dir().ok_or(Error::DataDirectory)?;
    let temporary = update::download_update(update, &directory, progress)?;
    #[cfg(target_family = "unix")]
    temporary
        .as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o755))?;
    temporary.as_file().sync_all()?;
    let destination = directory.join(format!("yt-dlp{}", env::consts::EXE_SUFFIX));
    temporary
        .persist(&destination)
        .map_err(|error| error.error)?;
    Ok(destination)
}

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Local) {
        return path;
    }
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("yt-dlp")
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 0).map_err(Error::from)
}
