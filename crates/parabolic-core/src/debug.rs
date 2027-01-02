use crate::{
    app, aria2,
    config::{self, Configure},
    database, deno, ffmpeg, network, translation, ytdlp,
};
use semver::Version;
use serde_json::Value;
use std::{
    env,
    fmt::{Display, Write},
    fs,
    path::Path,
};

pub fn report() -> String {
    let mut report = String::new();
    writeln!(
        report,
        "## System\n- Version: `{}`\n- Operating System: `{}`\n- Architecture: `{}`\n- Deployment Mode: `{:?}`\n- Running From: `{}`\n- System Locale: `{}`\n- App Language: `{}`",
        *app::VERSION,
        whoami::distro().unwrap_or_else(|error| format!("unknown ({error})")),
        env::consts::ARCH,
        *app::DEPLOYMENT_MODE,
        env::current_exe().unwrap_or_default().display(),
        sys_locale::get_locale().unwrap_or_else(|| "unknown".to_owned()),
        translation::current_language()
    )
    .ok();
    match network::Options::load() {
        Ok(options) => {
            let source = if !options.proxy_url().is_empty() {
                "settings"
            } else if network::has_proxy_environment_variable() {
                "environment"
            } else if network::system_proxy_url().is_some() {
                "system"
            } else {
                "not detected"
            };
            writeln!(report, "- Proxy Source: `{source}`").ok();
        }
        Err(error) => {
            writeln!(report, "- Proxy Source: `{error}`").ok();
        }
    }
    report.push_str("\n## Dependencies\n");
    append_tool(
        &mut report,
        "yt-dlp",
        ytdlp::version(),
        &ytdlp::executable_path(),
    );
    append_tool(
        &mut report,
        "ffmpeg",
        ffmpeg::version(),
        ffmpeg::executable_path(),
    );
    append_tool(
        &mut report,
        "aria2c",
        aria2::version(),
        aria2::executable_path(),
    );
    append_tool(
        &mut report,
        "deno",
        deno::version(),
        &deno::executable_path(),
    );
    match ytdlp::plugins_path().map(fs::read_dir) {
        Some(Ok(entries)) => {
            let mut names: Vec<_> = entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            writeln!(report, "- yt-dlp Plugins: `{}`", names.join(", ")).ok();
        }
        Some(Err(error)) => {
            writeln!(report, "- yt-dlp Plugins: `{error}`").ok();
        }
        None => report.push_str("- yt-dlp Plugins: `not found`\n"),
    }
    writeln!(
        report,
        "\n## Database\n- Path: `{}`",
        database::path().display()
    )
    .ok();
    match database::connect() {
        Ok(connection) => {
            writeln!(
                report,
                "- Schema Version: `{}`\n- History Records: `{}`\n- Recoverable Downloads: `{}`\n- Credentials: `{}`",
                connection
                    .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string()),
                connection
                    .query_row("SELECT COUNT(*) FROM history", [], |row| row.get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string()),
                connection
                    .query_row("SELECT COUNT(*) FROM recovery", [], |row| row.get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string()),
                connection
                    .query_row("SELECT COUNT(*) FROM credentials", [], |row| row.get::<_, i64>(0))
                    .map_or_else(|error| error.to_string(), |value| value.to_string())
            )
            .ok();
        }
        Err(error) => {
            writeln!(report, "- Error: `{error}`").ok();
        }
    }
    report.push_str("\n## Settings\n");
    let settings = database::connect()
        .map_err(config::Error::from)
        .and_then(|connection| {
            let mut statement = connection.prepare("SELECT key, value FROM config ORDER BY key")?;
            let rows = statement
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        });
    match settings {
        Ok(settings) => {
            if settings.is_empty() {
                report.push_str("- `[Default]`\n");
            }
            for (key, mut value) in settings {
                redact(&mut value);
                writeln!(report, "- `{key} = {value}`").ok();
            }
        }
        Err(error) => {
            writeln!(report, "- `{error}`").ok();
        }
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

fn append_tool(
    report: &mut String,
    name: &str,
    version: Result<Version, impl Display>,
    path: &Path,
) {
    writeln!(
        report,
        "- {name}: `{} ({})`",
        version.map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        path.display()
    )
    .ok();
}

fn redact(value: &mut Value) {
    match *value {
        Value::Array(ref mut values) => values.iter_mut().for_each(redact),
        Value::Object(ref mut object) => {
            for (key, value) in object {
                if let Value::String(ref mut text) = *value {
                    if matches!(key.as_str(), "args" | "ytdlpArguments") && !text.is_empty() {
                        *text = "<redacted>".to_owned();
                    }
                    if key.as_str() == "proxyUrl"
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
        Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => {}
    }
}
