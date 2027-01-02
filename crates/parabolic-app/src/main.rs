#![windows_subsystem = "windows"]

#[cfg(target_os = "linux")]
use parabolic_linux::run;
#[cfg(target_os = "macos")]
use parabolic_macos::run;
#[cfg(target_os = "windows")]
use parabolic_windows::run;

fn main() {
    run();
}
