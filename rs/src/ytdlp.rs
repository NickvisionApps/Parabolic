use crate::{deno, dependencies, ffmpeg, keyring};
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
    io,
    path::PathBuf,
    process::Stdio,
};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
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
            .and_then(|path| path.parent().map(|directory| directory.join("plugins")))
            .filter(|plugins| plugins.exists())
        {
            arguments.push("--plugins".into());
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
    let Some(stdout) = child.stdout().take() else {
        return Err(Error::MissingOutput);
    };
    let Some(mut stderr) = child.stderr().take() else {
        return Err(Error::MissingOutput);
    };
    let mut output = Vec::new();
    let mut error = Vec::new();
    tokio::select! {
        result = async {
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
                    Ok::<(), io::Error>(())
                },
                stderr.read_to_end(&mut error)
            )
        } => {
            result?;
        }
        _ = options.cancellation_token.cancelled() => {
            let _ = child.start_kill();
            let _ = child.wait().await;
            return Err(Error::Cancelled);
        }
    }
    match child.wait().await? {
        _ if options.cancellation_token.is_cancelled() => Err(Error::Cancelled),
        status if !status.success() => {
            Err(Error::Failed(String::from_utf8_lossy(&error).into_owned()))
        }
        _ => Ok(String::from_utf8_lossy(&output).into_owned()),
    }
}
