#[cfg(target_family = "unix")]
use process_wrap::std::ProcessGroup;
#[cfg(target_os = "linux")]
use process_wrap::std::PropagateThreadDeath;
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop};
#[cfg(target_os = "windows")]
use process_wrap::std::{CreationFlags, JobObject};
use std::{
    ffi::OsStr,
    io::{self, BufRead},
    process::{ExitStatus, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub type OutputCallback<'a> = dyn Fn(&str) + Sync + 'a;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the operation was cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    is_cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Acquire)
    }
}

pub fn run(
    program: impl AsRef<OsStr>,
    arguments: impl IntoIterator<Item = impl AsRef<OsStr>>,
    output_callback: Option<&OutputCallback>,
    cancellation_token: &CancellationToken,
) -> Result<Output, Error> {
    if cancellation_token.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut child = spawn(program, arguments)?;
    let (Some(stdout), Some(stderr)) = (child.stdout().take(), child.stderr().take()) else {
        return Err(io::Error::other("failed to read process output").into());
    };
    thread::scope(|scope| -> Result<Output, Error> {
        let stdout = scope.spawn(|| read_pipe(stdout, output_callback));
        let stderr = scope.spawn(|| read_pipe(stderr, output_callback));
        let status = wait(&mut *child, cancellation_token);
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
    let mut start = 0;
    loop {
        let buffer = reader.fill_buf()?;
        if buffer.is_empty() {
            if let Some(callback) = callback
                && start < output.len()
            {
                callback(&String::from_utf8_lossy(&output[start..]));
            }
            return Ok(output);
        }
        let read = output.len();
        output.extend_from_slice(buffer);
        let length = buffer.len();
        reader.consume(length);
        if let Some(callback) = callback {
            for index in read..output.len() {
                if matches!(output[index], b'\n' | b'\r') {
                    if output[index] == b'\r' || index == 0 || output[index - 1] != b'\r' {
                        callback(&String::from_utf8_lossy(&output[start..index]));
                    }
                    start = index + 1;
                }
            }
        }
    }
}

fn spawn(
    program: impl AsRef<OsStr>,
    arguments: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<Box<dyn ChildWrapper>, io::Error> {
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
    command.spawn()
}

fn wait(
    child: &mut dyn ChildWrapper,
    cancellation_token: &CancellationToken,
) -> Result<ExitStatus, Error> {
    loop {
        if cancellation_token.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        thread::sleep(Duration::from_millis(50));
    }
}
