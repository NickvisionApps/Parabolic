use crate::{deno, dependencies, ffmpeg, keyring, process};
use std::{env, io, path::PathBuf};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio_util::sync::CancellationToken;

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
    arguments: Vec<String>,
    cancellation_token: CancellationToken,
    output_callback: Option<ProcessOutputCallback>,
}

impl Options {
    pub fn new(
        url: impl Into<String>,
        output_callback: Option<ProcessOutputCallback>,
        cancellation_token: CancellationToken,
    ) -> Self {
        let mut arguments = vec![
            executable_path().to_string_lossy().into_owned(),
            url.into(),
            "--ignore-config".to_owned(),
            "--no-warnings".to_owned(),
            "--ffmpeg-location".to_owned(),
            ffmpeg::executable_path().to_string_lossy().into_owned(),
            "--js-runtimes".to_owned(),
            format!("deno:{}", deno::executable_path().display()),
            "--paths".to_owned(),
            format!("temp:{}", dirs::cache_dir().unwrap_or_default().display()),
        ];
        if let Some(plugins) = env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|directory| directory.join("plugins")))
            .filter(|plugins| plugins.exists())
        {
            arguments.push("--plugins".to_owned());
            arguments.push(plugins.to_string_lossy().into_owned());
        }
        Self {
            arguments,
            cancellation_token,
            output_callback,
        }
    }

    pub fn add_argument(&mut self, argument: impl Into<String>) {
        self.arguments.push(argument.into());
    }

    pub fn add_arguments(&mut self, arguments: impl IntoIterator<Item = String>) {
        self.arguments.extend(arguments);
    }

    pub fn add_credential(&mut self, credential: Option<&keyring::Credential>) {
        if let Some(credential) = credential
            && !credential.password().is_empty()
        {
            if credential.username().is_empty() {
                self.arguments.extend([
                    "--video-password".to_owned(),
                    credential.password().to_owned(),
                ]);
            } else {
                self.arguments.extend([
                    "--username".to_owned(),
                    credential.username().to_owned(),
                    "--password".to_owned(),
                    credential.password().to_owned(),
                ]);
            }
        }
    }

    pub fn arguments(&self) -> &[String] {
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
    let mut process = process::Process::spawn(&options.arguments)?;
    let (Some(stdout), Some(mut stderr)) = (process.stdout(), process.stderr()) else {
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
            process.kill();
            let _ = process.wait().await;
            return Err(Error::Cancelled);
        }
    }
    match process.wait().await? {
        _ if options.cancellation_token.is_cancelled() => Err(Error::Cancelled),
        status if !status.success() => {
            Err(Error::Failed(String::from_utf8_lossy(&error).into_owned()))
        }
        _ => Ok(String::from_utf8_lossy(&output).into_owned()),
    }
}
