use crate::{
    aria2,
    config::{self, Configure},
    database, deno, ffmpeg, network,
    process::CancellationToken,
    translation, update, ytdlp,
};
use semver::Version;
use serde_json::Value;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub const CHANGELOG: &str = include_str!("../../../resources/CHANGELOG.md");
pub const COPYRIGHT: &str = "Copyright (c) 2021-2027 Nickvision";
pub static DEPLOYMENT_MODE: LazyLock<DeploymentMode> = LazyLock::new(|| {
    if cfg!(target_os = "macos")
        && env::current_exe().is_ok_and(|path| {
            path.ancestors()
                .nth(3)
                .and_then(Path::extension)
                .is_some_and(|extension| extension == "app")
        })
    {
        DeploymentMode::MacOsBundle
    } else if cfg!(target_os = "linux") && fs::exists("/.flatpak-info").unwrap_or_default() {
        DeploymentMode::Flatpak
    } else if cfg!(target_os = "linux") && env::var_os("APPIMAGE").is_some() {
        DeploymentMode::AppImage
    } else if cfg!(target_os = "linux")
        && fs::exists("/proc/sys/fs/binfmt_misc/WSLInterop").unwrap_or_default()
    {
        DeploymentMode::Wsl
    } else {
        DeploymentMode::Local
    }
});
pub const DESCRIPTION: &str = "Download web video and audio";
pub const DISCUSSIONS_URL: &str = "https://github.com/NickvisionApps/Parabolic/discussions";
pub const ID: &str = "org.nickvision.tubeconverter";
pub const ISSUES_URL: &str = "https://github.com/NickvisionApps/Parabolic/issues";
pub const NAME: &str = "Nickvision Parabolic";
pub const REPO_NAME: &str = "Parabolic";
pub const REPO_OWNER: &str = "NickvisionApps";
pub const REPO_URL: &str = "https://github.com/NickvisionApps/Parabolic";
pub const SHORT_NAME: &str = "Parabolic";
pub static VERSION: LazyLock<Version> = LazyLock::new(|| {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_else(|_| Version::new(0, 0, 0))
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    App,
    Deno,
    Ytdlp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeploymentMode {
    AppImage,
    Flatpak,
    Local,
    MacOsBundle,
    Wsl,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the cache directory could not be determined")]
    CacheDirectory,
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error(transparent)]
    Deno(#[from] deno::Error),
    #[error("the asset name is invalid")]
    InvalidAsset,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Update(#[from] update::Error),
    #[error(transparent)]
    Ytdlp(#[from] ytdlp::Error),
}

pub fn check_for_updates() -> Result<Option<update::Info>, Error> {
    let mut failure = None;
    if !cfg!(target_os = "linux") || *DEPLOYMENT_MODE == DeploymentMode::AppImage {
        match update::check_for_updates(
            REPO_OWNER,
            REPO_NAME,
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            "NickvisionParabolic-arm64.AppImage",
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            "NickvisionParabolic-x64.AppImage",
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            "NickvisionParabolic-arm64.dmg",
            #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
            "NickvisionParabolic-x64.dmg",
            #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
            "NickvisionParabolicSetup-arm64.exe",
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            "NickvisionParabolicSetup-x64.exe",
            #[cfg(not(all(
                any(target_os = "linux", target_os = "macos", target_os = "windows"),
                any(target_arch = "aarch64", target_arch = "x86_64")
            )))]
            compile_error!("unsupported platform"),
            update::Options::load()?.allow_preview_updates(),
            false,
        ) {
            Ok(Some(info)) if info.version().cmp_precedence(&VERSION).is_gt() => {
                return Ok(Some(info));
            }
            Ok(_) => {}
            Err(error) => failure = Some(Error::from(error)),
        }
    }
    match ytdlp::check_for_updates() {
        Ok(Some(info)) => return Ok(Some(info)),
        Ok(None) => {}
        Err(error) => {
            failure.get_or_insert(Error::from(error));
        }
    }
    match deno::check_for_updates() {
        Ok(Some(info)) => return Ok(Some(info)),
        Ok(None) => {}
        Err(error) => {
            failure.get_or_insert(Error::from(error));
        }
    }
    failure.map_or(Ok(None), Err)
}

pub fn debugging_information() -> String {
    let mut report = format!(
        "## System\n- Version: `{}`\n- Operating System: `{}`\n- Architecture: `{}`\n- Deployment Mode: `{:?}`\n- Running From: `{}`\n- System Locale: `{}`\n- App Language: `{}`\n",
        *VERSION,
        whoami::distro().unwrap_or_else(|error| format!("unknown ({error})")),
        env::consts::ARCH,
        *DEPLOYMENT_MODE,
        env::current_exe().unwrap_or_default().display(),
        sys_locale::get_locale().unwrap_or_else(|| "unknown".to_owned()),
        translation::current_language()
    );
    match network::Options::load() {
        Ok(options) => {
            report += &format!(
                "- Proxy Source: `{}`\n",
                if !options.proxy_url().is_empty() {
                    "settings"
                } else if network::has_proxy_environment_variable() {
                    "environment"
                } else if network::system_proxy_url().is_some() {
                    "system"
                } else {
                    "not detected"
                }
            );
        }
        Err(error) => report += &format!("- Proxy Source: `{error}`\n"),
    }
    report += "\n## Dependencies\n";
    report += &format!(
        "- yt-dlp: `{} ({})`\n",
        ytdlp::version().map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        ytdlp::executable_path().display()
    );
    report += &format!(
        "- ffmpeg: `{} ({})`\n",
        ffmpeg::version().map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        ffmpeg::executable_path().display()
    );
    report += &format!(
        "- aria2c: `{} ({})`\n",
        aria2::version().map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        aria2::executable_path().display()
    );
    report += &format!(
        "- deno: `{} ({})`\n",
        deno::version().map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        deno::executable_path().display()
    );
    match ytdlp::plugins_path().map(fs::read_dir) {
        Some(Ok(entries)) => {
            let mut names: Vec<_> = entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            report += &format!("- yt-dlp Plugins: `{}`\n", names.join(", "));
        }
        Some(Err(error)) => report += &format!("- yt-dlp Plugins: `{error}`\n"),
        None => report += "- yt-dlp Plugins: `not found`\n",
    }
    report += &format!("\n## Database\n- Path: `{}`\n", database::path().display());
    match database::connect() {
        Ok(connection) => {
            report += &format!(
                "- Schema Version: `{}`\n",
                connection
                    .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string())
            );
            report += &format!(
                "- History Records: `{}`\n",
                connection
                    .query_row("SELECT COUNT(*) FROM history", [], |row| row
                        .get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string())
            );
            report += &format!(
                "- Recoverable Downloads: `{}`\n",
                connection
                    .query_row("SELECT COUNT(*) FROM recovery", [], |row| row
                        .get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string())
            );
            report += &format!(
                "- Credentials: `{}`\n",
                connection
                    .query_row("SELECT COUNT(*) FROM credentials", [], |row| row
                        .get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string())
            );
        }
        Err(error) => report += &format!("- Error: `{error}`\n"),
    }
    report += "\n## Settings\n";
    match config::all_rows() {
        Ok(settings) => {
            if settings.is_empty() {
                report += "- `[Default]`\n";
            }
            for (key, mut value) in settings {
                redact(&mut value);
                report += &format!("- `{key} = {value}`\n");
            }
        }
        Err(error) => report += &format!("- `{error}`\n"),
    }
    if let Some(home) = dirs::home_dir().filter(|home| home.parent().is_some()) {
        let home = home.to_string_lossy();
        if cfg!(windows) {
            for home in [home.replace('\\', "\\\\"), home.into_owned()] {
                let home = home.replace('/', "\\").to_ascii_lowercase();
                while let Some(index) = report.replace('/', "\\").to_ascii_lowercase().find(&home) {
                    report.replace_range(index..index + home.len(), "~");
                }
            }
        } else {
            report = report.replace(home.as_ref(), "~");
        }
    }
    report
}

pub fn download_update(
    update: &update::Info,
    progress: &update::ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<PathBuf, Error> {
    match update.component() {
        Component::App => {
            let directory = dirs::cache_dir()
                .ok_or(Error::CacheDirectory)?
                .join(REPO_OWNER)
                .join(REPO_NAME);
            let destination = directory.join(
                Path::new(update.asset_name())
                    .file_name()
                    .ok_or(Error::InvalidAsset)?,
            );
            update::download_update(update, &directory, progress, cancellation_token)?
                .persist(&destination)
                .map_err(|error| error.error)?;
            Ok(destination)
        }
        Component::Deno => Ok(deno::download_update(update, progress, cancellation_token)?),
        Component::Ytdlp => Ok(ytdlp::download_update(
            update,
            progress,
            cancellation_token,
        )?),
    }
}

fn redact(value: &mut Value) {
    match value {
        Value::Array(values) => values.iter_mut().for_each(redact),
        Value::Object(object) => {
            for (key, value) in object {
                if let Value::String(text) = value {
                    if matches!(key.as_str(), "args" | "ytdlpArguments") && !text.is_empty() {
                        *text = "<redacted>".to_owned();
                    } else if key.as_str() == "proxyUrl"
                        && let Some((credentials, address)) = text.rsplit_once('@')
                    {
                        *text = match credentials.split_once("://") {
                            Some((scheme, _)) => format!("{scheme}://<redacted>@{address}"),
                            None => format!("<redacted>@{address}"),
                        };
                    }
                } else {
                    redact(value);
                }
            }
        }
        _ => {}
    }
}
