use crate::translation;
use num_traits::ToPrimitive;
use std::time::Duration;

pub trait Privacy {
    fn redact_home(&mut self);
}

impl Privacy for String {
    fn redact_home(&mut self) {
        if let Some(home) = dirs::home_dir().filter(|home| home.parent().is_some()) {
            let home = home.to_string_lossy();
            if cfg!(windows) {
                for home in [home.replace('\\', "\\\\"), home.into_owned()] {
                    let home = home.replace('/', "\\").to_ascii_lowercase();
                    while let Some(index) = self.replace('/', "\\").to_ascii_lowercase().find(&home)
                    {
                        self.replace_range(index..index + home.len(), "~");
                    }
                }
            } else {
                *self = self.replace(home.as_ref(), "~");
            }
        }
    }
}

pub fn bitrate(kilobits_per_second: f64) -> String {
    format!("{kilobits_per_second}k")
}

pub fn eta(seconds: f64) -> String {
    let seconds = seconds.round().to_u64().unwrap_or_default();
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
    let bytes = bytes.to_f64().unwrap_or_default();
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
