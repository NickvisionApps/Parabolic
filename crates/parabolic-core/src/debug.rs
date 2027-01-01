use crate::{
    app, aria2,
    config::{self, Configure},
    database, deno, ffmpeg, network, translation, ytdlp,
};
use rusqlite::Connection;
use semver::Version;
use serde_json::Value;
use std::{env, fmt::Display, fs, path::Path};

pub fn report() -> String {
    let mut report = String::new();
    append_system(&mut report);
    append_dependencies(&mut report);
    append_database(&mut report);
    append_settings(&mut report);
    redact_home(&mut report);
    report
}

fn append_database(report: &mut String) {
    *report += &format!("\n## Database\n- Path: `{}`\n", database::path().display());
    match database::connect() {
        Ok(connection) => {
            *report += &format!(
                "- Schema Version: `{}`\n",
                query_number(&connection, "PRAGMA user_version")
            );
            *report += &format!(
                "- History Records: `{}`\n",
                query_number(&connection, "SELECT COUNT(*) FROM history")
            );
            *report += &format!(
                "- Recoverable Downloads: `{}`\n",
                query_number(&connection, "SELECT COUNT(*) FROM recovery")
            );
            *report += &format!(
                "- Credentials: `{}`\n",
                query_number(&connection, "SELECT COUNT(*) FROM credentials")
            );
        }
        Err(error) => *report += &format!("- Error: `{error}`\n"),
    }
}

fn append_dependencies(report: &mut String) {
    *report += "\n## Dependencies\n";
    append_tool(
        report,
        "yt-dlp",
        ytdlp::version(),
        &ytdlp::executable_path(),
    );
    append_tool(
        report,
        "ffmpeg",
        ffmpeg::version(),
        ffmpeg::executable_path(),
    );
    append_tool(report, "aria2c", aria2::version(), aria2::executable_path());
    append_tool(report, "deno", deno::version(), &deno::executable_path());
    append_plugins(report);
}

fn append_plugins(report: &mut String) {
    match ytdlp::plugins_path().map(fs::read_dir) {
        Some(Ok(entries)) => {
            let mut names: Vec<_> = entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            *report += &format!("- yt-dlp Plugins: `{}`\n", names.join(", "));
        }
        Some(Err(error)) => *report += &format!("- yt-dlp Plugins: `{error}`\n"),
        None => *report += "- yt-dlp Plugins: `not found`\n",
    }
}

fn append_settings(report: &mut String) {
    *report += "\n## Settings\n";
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
                *report += "- `[Default]`\n";
            }
            for (key, mut value) in settings {
                redact(&mut value);
                *report += &format!("- `{key} = {value}`\n");
            }
        }
        Err(error) => *report += &format!("- `{error}`\n"),
    }
}

fn append_system(report: &mut String) {
    *report += &format!(
        "## System\n- Version: `{}`\n- Operating System: `{}`\n- Architecture: `{}`\n- Deployment Mode: `{:?}`\n- Running From: `{}`\n- System Locale: `{}`\n- App Language: `{}`\n",
        *app::VERSION,
        whoami::distro().unwrap_or_else(|error| format!("unknown ({error})")),
        env::consts::ARCH,
        *app::DEPLOYMENT_MODE,
        env::current_exe().unwrap_or_default().display(),
        sys_locale::get_locale().unwrap_or_else(|| "unknown".to_owned()),
        translation::current_language()
    );
    match network::Options::load() {
        Ok(options) => {
            *report += &format!(
                "- Proxy Source: `{}`\n",
                if options.proxy_url().is_empty() {
                    "system"
                } else {
                    "settings"
                }
            );
        }
        Err(error) => *report += &format!("- Proxy Source: `{error}`\n"),
    }
}

fn append_tool(
    report: &mut String,
    name: &str,
    version: Result<Version, impl Display>,
    path: &Path,
) {
    *report += &format!(
        "- {name}: `{} ({})`\n",
        version.map_or_else(
            |error| format!("unavailable: {error}"),
            |version| version.to_string()
        ),
        path.display()
    );
}

fn query_number(connection: &Connection, query: &str) -> String {
    connection
        .query_row(query, [], |row| row.get::<_, i64>(0))
        .map_or_else(|error| error.to_string(), |value| value.to_string())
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

fn redact_home(report: &mut String) {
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
            *report = report.replace(home.as_ref(), "~");
        }
    }
}
