#![windows_subsystem = "windows"]

#[cfg(target_os = "linux")]
pub use parabolic_linux::run;
#[cfg(target_os = "macos")]
pub use parabolic_macos::run;
#[cfg(target_os = "windows")]
pub use parabolic_windows::run;

fn main() {
    run();
}
