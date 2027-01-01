use crate::translation;
use std::time::Duration;

pub fn bitrate(kilobits_per_second: f64) -> String {
    format!("{kilobits_per_second}k")
}

pub fn eta(seconds: f64) -> String {
    let seconds = Duration::try_from_secs_f64(seconds.round())
        .unwrap_or_default()
        .as_secs();
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

pub fn size(bytes: u64) -> String {
    let bytes = Duration::from_secs(bytes).as_secs_f64();
    if bytes >= 1024.0 * 1024.0 * 1024.0 {
        translation::_f("{0:.2f} GiB", &[&(bytes / (1024.0 * 1024.0 * 1024.0))])
    } else if bytes >= 1024.0 * 1024.0 {
        translation::_f("{0:.2f} MiB", &[&(bytes / (1024.0 * 1024.0))])
    } else if bytes >= 1024.0 {
        translation::_f("{0:.2f} KiB", &[&(bytes / 1024.0)])
    } else {
        translation::_f("{0:.2f} B", &[&bytes])
    }
}

pub fn speed(bytes_per_second: f64) -> String {
    if bytes_per_second >= 1024.0 * 1024.0 * 1024.0 {
        translation::_f(
            "{0:.2f} GiB/s",
            &[&(bytes_per_second / (1024.0 * 1024.0 * 1024.0))],
        )
    } else if bytes_per_second >= 1024.0 * 1024.0 {
        translation::_f("{0:.2f} MiB/s", &[&(bytes_per_second / (1024.0 * 1024.0))])
    } else if bytes_per_second >= 1024.0 {
        translation::_f("{0:.2f} KiB/s", &[&(bytes_per_second / 1024.0)])
    } else {
        translation::_f("{0:.2f} B/s", &[&bytes_per_second])
    }
}

pub fn time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
