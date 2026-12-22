#[cfg(windows)]
use std::ffi::c_void;
use std::{
    io,
    process::{ExitStatus, Stdio},
};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
#[cfg(windows)]
use windows::{
    Win32::Foundation::{CloseHandle, HANDLE},
    Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_BASIC_LIMIT_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
    },
    Win32::System::Threading::CREATE_NO_WINDOW,
    core::PCWSTR,
};

pub struct Process {
    child: Child,
    #[cfg(windows)]
    job: Option<isize>,
}

impl Process {
    pub fn spawn(arguments: &[String]) -> Result<Self, io::Error> {
        let (program, arguments) = arguments
            .split_first()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no program to spawn"))?;
        let mut command = Command::new(program);
        command
            .args(arguments)
            .kill_on_drop(true)
            .stderr(Stdio::piped())
            .stdin(Stdio::null())
            .stdout(Stdio::piped());
        #[cfg(unix)]
        command.process_group(0);
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW.0);
        #[cfg(target_os = "linux")]
        unsafe {
            command.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                Ok(())
            });
        }
        let child = command.spawn()?;
        #[cfg(windows)]
        let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .ok()
            .map(|job| {
                unsafe {
                    let _ = SetInformationJobObject(
                        job,
                        JobObjectExtendedLimitInformation,
                        (&JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
                            BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
                                LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                                ..Default::default()
                            },
                            ..Default::default()
                        } as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION)
                            .cast::<c_void>(),
                        size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                    );
                    if let Some(handle) = child.raw_handle() {
                        let _ = AssignProcessToJobObject(job, HANDLE(handle));
                    }
                }
                job.0 as isize
            });
        Ok(Self {
            child,
            #[cfg(windows)]
            job,
        })
    }

    pub fn kill(&mut self) {
        #[cfg(windows)]
        {
            if let Some(job) = self.job {
                let _ = unsafe { TerminateJobObject(HANDLE(job as *mut c_void), 1) };
                return;
            }
        }
        #[cfg(unix)]
        {
            if let Some(pid) = self.child.id()
                && unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) } == 0
            {
                return;
            }
        }
        let _ = self.child.start_kill();
    }

    pub fn stderr(&mut self) -> Option<ChildStderr> {
        self.child.stderr.take()
    }

    pub fn stdout(&mut self) -> Option<ChildStdout> {
        self.child.stdout.take()
    }

    pub async fn wait(&mut self) -> Result<ExitStatus, io::Error> {
        self.child.wait().await
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            if let Some(job) = self.job {
                let _ = unsafe { CloseHandle(HANDLE(job as *mut c_void)) };
            }
        }
        #[cfg(unix)]
        {
            if let Some(pid) = self.child.id() {
                unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) };
            }
        }
    }
}
