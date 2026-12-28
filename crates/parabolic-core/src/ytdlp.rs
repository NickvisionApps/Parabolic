use crate::{app, config, deno, dependencies, ffmpeg, keyring, process, update};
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

pub struct Options {
    arguments: Vec<OsString>,
    cancellation_token: process::CancellationToken,
    output_callback: Option<process::OutputCallback>,
}

impl Options {
    pub fn new(
        url: impl Into<OsString>,
        output_callback: Option<process::OutputCallback>,
        cancellation_token: process::CancellationToken,
    ) -> Self {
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
                    app::DeploymentMode::Local | app::DeploymentMode::Wsl => {
                        directory.join("plugins")
                    }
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
        Self {
            arguments,
            cancellation_token,
            output_callback,
        }
    }

    pub fn add_argument(&mut self, argument: impl Into<OsString>) {
        self.arguments.push(argument.into());
    }

    pub fn add_credential(&mut self, credential: Option<&keyring::Credential>) {
        if let Some(credential) = credential
            && !credential.password().is_empty()
        {
            if credential.username().is_empty() {
                self.add_argument("--video-password");
                self.add_argument(credential.password());
            } else {
                self.add_argument("--username");
                self.add_argument(credential.username());
                self.add_argument("--password");
                self.add_argument(credential.password());
            }
        }
    }

    pub fn add_user_arguments(&mut self, arguments: &str) {
        let mut current = String::new();
        let mut in_quotes = false;
        let mut has_token = false;
        for c in arguments.chars() {
            if c == '"' {
                in_quotes = !in_quotes;
                has_token = true;
            } else if !in_quotes && matches!(c, ' ' | '\t'..='\r') {
                if has_token {
                    self.add_argument(mem::take(&mut current));
                    has_token = false;
                }
            } else {
                current.push(c);
                has_token = true;
            }
        }
        if has_token {
            self.add_argument(current);
        }
    }

    pub fn arguments(&self) -> &[OsString] {
        &self.arguments
    }

    pub fn cancellation_token(&self) -> &process::CancellationToken {
        &self.cancellation_token
    }

    pub fn output_callback(&self) -> Option<&process::OutputCallback> {
        self.output_callback.as_ref()
    }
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
    progress: impl Fn(u64, u64),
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
