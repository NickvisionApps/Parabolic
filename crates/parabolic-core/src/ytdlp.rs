use crate::{app, config, deno, dependencies, ffmpeg, keyring, update};
#[cfg(target_family = "unix")]
use process_wrap::std::ProcessGroup;
#[cfg(target_os = "linux")]
use process_wrap::std::PropagateThreadDeath;
use process_wrap::std::{CommandWrap, KillOnDrop};
#[cfg(target_os = "windows")]
use process_wrap::std::{CreationFlags, JobObject};
use semver::Version;
#[cfg(target_family = "unix")]
use std::os::unix::fs::PermissionsExt;
use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, BufRead},
    mem,
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub type ProcessOutputCallback = Box<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the operation was cancelled")]
    Cancelled,
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error("the data directory could not be determined")]
    DataDirectory,
    #[error(transparent)]
    Dependencies(#[from] dependencies::Error),
    #[error("{0}")]
    Failed(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("failed to read yt-dlp output")]
    MissingOutput,
    #[error(transparent)]
    Update(#[from] update::Error),
}

#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    is_canceled: Arc<AtomicBool>,
}

pub struct Options {
    arguments: Vec<OsString>,
    cancellation_token: CancellationToken,
    output_callback: Option<ProcessOutputCallback>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.is_canceled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_canceled.load(Ordering::Acquire)
    }
}

impl Options {
    pub fn new(
        url: impl Into<OsString>,
        output_callback: Option<ProcessOutputCallback>,
        cancellation_token: CancellationToken,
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

    pub fn cancellation_token(&self) -> &CancellationToken {
        &self.cancellation_token
    }

    pub fn output_callback(&self) -> Option<&ProcessOutputCallback> {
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

pub fn execute(options: &Options) -> Result<String, Error> {
    if options.cancellation_token.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut command = CommandWrap::with_new(executable_path(), |command| {
        command
            .args(options.arguments())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    });
    command.wrap(KillOnDrop);
    #[cfg(target_family = "unix")]
    command.wrap(ProcessGroup::leader());
    #[cfg(target_os = "linux")]
    command.wrap(PropagateThreadDeath::default());
    #[cfg(target_os = "windows")]
    command
        .wrap(CreationFlags(CREATE_NO_WINDOW.0))
        .wrap(JobObject);
    let mut child = command.spawn()?;
    let (Some(stdout), Some(stderr)) = (child.stdout().take(), child.stderr().take()) else {
        let _ = child.kill();
        return Err(Error::MissingOutput);
    };
    let (status, output, error) = thread::scope(|scope| -> Result<_, Error> {
        let stdout = scope.spawn(|| read_pipe(stdout, options.output_callback()));
        let stderr = scope.spawn(|| read_pipe(stderr, options.output_callback()));
        let status = loop {
            if options.cancellation_token().is_cancelled() {
                break Err(Error::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(error) => break Err(error.into()),
            }
        };
        if status.is_err() {
            let _ = child.kill();
        };
        let stdout = stdout
            .join()
            .map_err(|_| io::Error::other("failed to read yt-dlp output"));
        let stderr = stderr
            .join()
            .map_err(|_| io::Error::other("failed to read yt-dlp output"));
        Ok((status?, stdout??, stderr??))
    })?;
    if !status.success() {
        return Err(Error::Failed(String::from_utf8_lossy(&error).into_owned()));
    }
    Ok(String::from_utf8(output)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

pub fn version() -> Result<Version, Error> {
    dependencies::version(executable_path(), "--version", 0).map_err(Error::from)
}

fn read_pipe(pipe: impl io::Read, callback: Option<&ProcessOutputCallback>) -> io::Result<Vec<u8>> {
    let mut reader = io::BufReader::new(pipe);
    let mut output = Vec::new();
    loop {
        let start = output.len();
        if reader.read_until(b'\n', &mut output)? == 0 {
            return Ok(output);
        }
        if let Some(callback) = callback {
            callback(String::from_utf8_lossy(&output[start..]).trim_end_matches(['\n', '\r']));
        }
    }
}
