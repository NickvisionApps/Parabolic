use crate::{cookies, deno, dependencies, extractor, ffmpeg, info, keyring};
#[cfg(unix)]
use process_wrap::tokio::ProcessGroup;
#[cfg(target_os = "linux")]
use process_wrap::tokio::PropagateThreadDeath;
use process_wrap::tokio::{CommandWrap, KillOnDrop};
#[cfg(windows)]
use process_wrap::tokio::{CreationFlags, JobObject};
use std::{
    env,
    ffi::{OsStr, OsString},
    io, mem,
    path::PathBuf,
    process::Stdio,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;
#[cfg(windows)]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub type ProcessOutputCallback = Box<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the operation was cancelled")]
    Cancelled,
    #[error("{0}")]
    Failed(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("failed to read yt-dlp output")]
    MissingOutput,
}

pub struct Options {
    arguments: Vec<OsString>,
    cancellation_token: CancellationToken,
    output_callback: Option<ProcessOutputCallback>,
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
            "--paths".into(),
            OsString::from_iter([
                OsStr::new("temp:"),
                dirs::cache_dir().unwrap_or_default().as_os_str(),
            ]),
        ];
        if let Some(plugins) = env::current_exe()
            .ok()
            .and_then(|path| {
                path.parent()
                    .map(|directory| match *info::APP_DEPLOYMENT_MODE {
                        info::DeploymentMode::AppImage | info::DeploymentMode::Flatpak => directory
                            .join("..")
                            .join("share")
                            .join(info::APP_ID)
                            .join("plugins"),
                        info::DeploymentMode::Local | info::DeploymentMode::Wsl => {
                            directory.join("plugins")
                        }
                        info::DeploymentMode::MacOsBundle => {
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

    pub fn add_arguments<I, A>(&mut self, arguments: I)
    where
        I: IntoIterator<Item = A>,
        A: Into<OsString>,
    {
        self.arguments.extend(arguments.into_iter().map(Into::into));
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

    pub fn add_extractor_options(&mut self, options: &extractor::Options) {
        if !options.proxy_url().is_empty() {
            self.add_argument("--proxy");
            self.add_argument(options.proxy_url());
        }
        if options.cookies_browser() != cookies::Browser::None {
            self.add_argument("--cookies-from-browser");
            self.add_argument(options.cookies_browser().to_argument_string());
        } else if options.cookies_path().exists() {
            self.add_argument("--cookies");
            self.add_argument(options.cookies_path());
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

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Local) {
        return path;
    }
    if let Some(path) = dependencies::find("yt-dlp", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("yt-dlp")
}

pub async fn execute(options: &Options) -> Result<String, Error> {
    if options.cancellation_token.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut command = CommandWrap::with_new(executable_path(), |command| {
        command
            .args(&options.arguments)
            .stderr(Stdio::piped())
            .stdin(Stdio::null())
            .stdout(Stdio::piped());
    });
    command.wrap(KillOnDrop);
    #[cfg(unix)]
    command.wrap(ProcessGroup::leader());
    #[cfg(target_os = "linux")]
    command.wrap(PropagateThreadDeath::default());
    #[cfg(windows)]
    command
        .wrap(CreationFlags(CREATE_NO_WINDOW))
        .wrap(JobObject);
    let mut child = command.spawn()?;
    let (Some(stdout), Some(stderr)) = (child.stdout().take(), child.stderr().take()) else {
        let _ = child.start_kill();
        let _ = child.wait().await;
        return Err(Error::MissingOutput);
    };
    let mut output = Vec::new();
    let mut error = Vec::new();
    match options
        .cancellation_token
        .run_until_cancelled(async {
            tokio::try_join!(
                async {
                    let mut stdout = BufReader::new(stdout);
                    let mut line = Vec::new();
                    while stdout.read_until(b'\n', &mut line).await? > 0 {
                        output.extend_from_slice(&line);
                        if let Some(callback) = &options.output_callback {
                            callback(String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']));
                        }
                        line.clear();
                    }
                    Ok(())
                },
                async {
                    let mut stderr = BufReader::new(stderr);
                    let mut line = Vec::new();
                    while stderr.read_until(b'\n', &mut line).await? > 0 {
                        error.extend_from_slice(&line);
                        if let Some(callback) = &options.output_callback {
                            callback(String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']));
                        }
                        line.clear();
                    }
                    Ok(())
                }
            )
        })
        .await
    {
        Some(Ok(_)) => {}
        result => {
            let _ = child.start_kill();
            let _ = child.wait().await;
            return Err(result
                .and_then(Result::err)
                .map_or(Error::Cancelled, Error::Io));
        }
    }
    if child.wait().await?.success() {
        Ok(String::from_utf8(output)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
    } else {
        Err(Error::Failed(String::from_utf8_lossy(&error).into_owned()))
    }
}
