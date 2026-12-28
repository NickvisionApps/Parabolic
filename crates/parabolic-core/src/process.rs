#[cfg(target_family = "unix")]
use process_wrap::std::ProcessGroup;
#[cfg(target_os = "linux")]
use process_wrap::std::PropagateThreadDeath;
use process_wrap::std::{CommandWrap, KillOnDrop};
#[cfg(target_os = "windows")]
use process_wrap::std::{CreationFlags, JobObject};
use std::{
    ffi::OsStr,
    io::{self, BufRead},
    process::{Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub type OutputCallback = Box<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the operation was cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("failed to read process output")]
    MissingOutput,
}

#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    is_canceled: Arc<AtomicBool>,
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

pub fn run(
    program: impl AsRef<OsStr>,
    arguments: impl IntoIterator<Item = impl AsRef<OsStr>>,
    cancellation_token: &CancellationToken,
    output_callback: Option<&OutputCallback>,
) -> Result<Output, Error> {
    if cancellation_token.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut command = CommandWrap::with_new(program, |command| {
        command
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    });
    #[cfg(target_family = "unix")]
    command.wrap(ProcessGroup::leader());
    #[cfg(target_os = "linux")]
    command.wrap(PropagateThreadDeath::default());
    #[cfg(target_os = "windows")]
    command
        .wrap(CreationFlags(CREATE_NO_WINDOW.0))
        .wrap(JobObject);
    command.wrap(KillOnDrop);
    let mut child = command.spawn()?;
    let (Some(stdout), Some(stderr)) = (child.stdout().take(), child.stderr().take()) else {
        let _ = child.kill();
        return Err(Error::MissingOutput);
    };
    thread::scope(|scope| -> Result<Output, Error> {
        let stdout = scope.spawn(|| read_pipe(stdout, output_callback));
        let stderr = scope.spawn(|| read_pipe(stderr, output_callback));
        let status = loop {
            if cancellation_token.is_cancelled() {
                break Err(Error::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(error) => break Err(error.into()),
            }
        };
        let _ = child.kill();
        let stdout = stdout
            .join()
            .map_err(|_| io::Error::other("failed to read process output"));
        let stderr = stderr
            .join()
            .map_err(|_| io::Error::other("failed to read process output"));
        Ok(Output {
            status: status?,
            stdout: stdout??,
            stderr: stderr??,
        })
    })
}

fn read_pipe(pipe: impl io::Read, callback: Option<&OutputCallback>) -> Result<Vec<u8>, io::Error> {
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
