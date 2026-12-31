use crate::{
    app,
    config::{self, Configure},
};
use gettext::Catalog;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fmt::Display,
    fs::{File, read_dir},
    iter,
    path::PathBuf,
    sync::{LazyLock, RwLock},
};

static CATALOG: LazyLock<RwLock<(Catalog, String)>> =
    LazyLock::new(|| RwLock::new((Catalog::empty(), "en-US".to_owned())));
pub const FOLLOW_SYSTEM_LANGUAGE: &str = "C";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    language: String,
}

impl Options {
    pub fn new(language: impl Into<String>) -> Self {
        let language = language.into();
        Self {
            language: if language.is_empty() {
                FOLLOW_SYSTEM_LANGUAGE.to_owned()
            } else {
                language
            },
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_language(&mut self, value: impl Into<String>) {
        let value = value.into();
        self.language = if value.is_empty() {
            FOLLOW_SYSTEM_LANGUAGE.to_owned()
        } else {
            value
        };
    }
}

impl Configure for Options {
    const KEY: &str = "translation_options";

    fn saved() -> Result<(), config::Error> {
        use_user_language().map_err(|Error::Config(error)| error)
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            language: FOLLOW_SYSTEM_LANGUAGE.to_owned(),
        }
    }
}

pub fn _f(msgid: &str, args: &[&dyn Display]) -> String {
    format(&_g(msgid), args)
}

pub fn _fn(msgid: &str, msgid_plural: &str, n: impl Into<u64>, args: &[&dyn Display]) -> String {
    format(&_n(msgid, msgid_plural, n), args)
}

pub fn _fp(msgctxt: &str, msgid: &str, args: &[&dyn Display]) -> String {
    format(&_p(msgctxt, msgid), args)
}

pub fn _fpn(
    msgctxt: &str,
    msgid: &str,
    msgid_plural: &str,
    n: impl Into<u64>,
    args: &[&dyn Display],
) -> String {
    format(&_pn(msgctxt, msgid, msgid_plural, n), args)
}

pub fn _g(msgid: &str) -> String {
    CATALOG
        .read()
        .expect("the catalog lock is poisoned")
        .0
        .gettext(msgid)
        .to_owned()
}

pub fn _n(msgid: &str, msgid_plural: &str, n: impl Into<u64>) -> String {
    CATALOG
        .read()
        .expect("the catalog lock is poisoned")
        .0
        .ngettext(msgid, msgid_plural, n.into())
        .to_owned()
}

pub fn _p(msgctxt: &str, msgid: &str) -> String {
    CATALOG
        .read()
        .expect("the catalog lock is poisoned")
        .0
        .pgettext(msgctxt, msgid)
        .to_owned()
}

pub fn _pn(msgctxt: &str, msgid: &str, msgid_plural: &str, n: impl Into<u64>) -> String {
    CATALOG
        .read()
        .expect("the catalog lock is poisoned")
        .0
        .npgettext(msgctxt, msgid, msgid_plural, n.into())
        .to_owned()
}

pub fn available_languages() -> &'static [String] {
    static AVAILABLE_LANGUAGES: LazyLock<Vec<String>> = LazyLock::new(|| {
        let mut languages = vec!["en-US".to_owned()];
        if let Ok(entries) = read_dir(locale_dir()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && path
                        .join("LC_MESSAGES")
                        .join(format!("{}.mo", app::SHORT_NAME.to_lowercase()))
                        .exists()
                    && let Some(name) = path.file_name().and_then(|name| name.to_str())
                {
                    let name = name.replace('_', "-");
                    if !languages.contains(&name) {
                        languages.push(name);
                    }
                }
            }
        }
        languages.sort();
        languages
    });
    &AVAILABLE_LANGUAGES
}

pub fn current_language() -> String {
    CATALOG
        .read()
        .expect("the catalog lock is poisoned")
        .1
        .clone()
}

pub fn use_user_language() -> Result<(), Error> {
    let options = Options::load()?;
    let language = if options.language() == FOLLOW_SYSTEM_LANGUAGE {
        sys_locale::get_locale().unwrap_or_default()
    } else {
        options.language().to_owned()
    };
    let available_languages = available_languages();
    let base = language.split('-').next().unwrap_or_default();
    let language = [
        language.as_str(),
        match base {
            "iw" => "he",
            "nb" | "no" => "nb-NO",
            "pt" => {
                if language == "pt" {
                    "pt-BR"
                } else {
                    "pt-PT"
                }
            }
            "tl" => "fil",
            "zh" => {
                if !language.split('-').any(|subtag| subtag == "Hans")
                    && language
                        .split('-')
                        .any(|subtag| matches!(subtag, "Hant" | "HK" | "MO" | "TW"))
                {
                    "zh-Hant"
                } else {
                    "zh-CN"
                }
            }
            base => base,
        },
    ]
    .into_iter()
    .find(|code| available_languages.iter().any(|l| l == code))
    .unwrap_or("en-US")
    .to_owned();
    let mut catalog = CATALOG.write().expect("the catalog lock is poisoned");
    if language != catalog.1 {
        catalog.0 = if language == "en-US" {
            Catalog::empty()
        } else {
            File::open(
                locale_dir()
                    .join(language.replace('-', "_"))
                    .join("LC_MESSAGES")
                    .join(format!("{}.mo", app::SHORT_NAME.to_lowercase())),
            )
            .ok()
            .and_then(|file| Catalog::parse(file).ok())
            .unwrap_or_else(Catalog::empty)
        };
    }
    catalog.1 = language;
    Ok(())
}

fn format(s: &str, args: &[&dyn Display]) -> String {
    let mut result = String::with_capacity(s.len());
    let mut rest = s;
    let mut next = 0;
    while let Some(start) = rest.find(['{', '}']) {
        result.push_str(&rest[..start]);
        rest = &rest[start..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            result.push_str(&rest[..1]);
            rest = &rest[2..];
            continue;
        }
        let Some((placeholder, after)) = rest
            .strip_prefix('{')
            .and_then(|placeholder| placeholder.split_once('}'))
        else {
            result.push_str(&rest[..1]);
            rest = &rest[1..];
            continue;
        };
        let (index, spec) = placeholder.split_once(':').unwrap_or((placeholder, ""));
        let mut chars = spec.chars();
        let (fill, align, spec) = match (chars.next(), chars.next()) {
            (Some(fill), Some(align @ ('<' | '^' | '>'))) => (fill, Some(align), chars.as_str()),
            (Some(align @ ('<' | '^' | '>')), _) => (' ', Some(align), &spec[1..]),
            _ => (' ', None, spec),
        };
        let (sign, spec) = spec
            .strip_prefix('+')
            .map_or((false, spec), |spec| (true, spec));
        let (zero, spec) = spec
            .strip_prefix('0')
            .map_or((false, spec), |spec| (true, spec));
        let (width, spec) = spec.split_at(
            spec.find(|c: char| !c.is_ascii_digit())
                .unwrap_or(spec.len()),
        );
        let (precision, spec) = match spec.strip_prefix('.') {
            Some(spec) => {
                let (precision, spec) = spec.split_at(
                    spec.find(|c: char| !c.is_ascii_digit())
                        .unwrap_or(spec.len()),
                );
                (Some(precision), spec)
            }
            None => (None, spec),
        };
        let (Ok(position), "", Ok(width), Ok(precision)) = (
            if index.is_empty() {
                Ok(next)
            } else {
                index.parse::<usize>()
            },
            spec.strip_prefix('f').unwrap_or(spec),
            if width.is_empty() {
                Ok(0)
            } else {
                width.parse::<usize>()
            },
            precision.map(str::parse).transpose(),
        ) else {
            result.push('{');
            rest = &rest[1..];
            continue;
        };
        if index.is_empty() {
            next += 1;
        }
        rest = after;
        let Some(arg) = args.get(position) else {
            result.push('{');
            result.push_str(placeholder);
            result.push('}');
            continue;
        };
        let mut value = match precision {
            Some(precision) => format!("{:.*}", precision, arg),
            None => arg.to_string(),
        };
        let numeric = value.parse::<f64>().is_ok();
        if sign && numeric && !value.starts_with('-') {
            value.insert(0, '+');
        }
        let padding = width.saturating_sub(value.chars().count());
        if zero && numeric {
            value.insert_str(
                usize::from(value.starts_with(['+', '-'])),
                &"0".repeat(padding),
            );
            result.push_str(&value);
        } else {
            let left = match align.unwrap_or(if numeric { '>' } else { '<' }) {
                '>' => padding,
                '^' => padding / 2,
                _ => 0,
            };
            result.extend(iter::repeat_n(fill, left));
            result.push_str(&value);
            result.extend(iter::repeat_n(fill, padding - left));
        }
    }
    result.push_str(rest);
    result
}

fn locale_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent().map(|directory| match *app::DEPLOYMENT_MODE {
                app::DeploymentMode::AppImage | app::DeploymentMode::Flatpak => {
                    directory.join("..").join("share").join("locale")
                }
                app::DeploymentMode::Local | app::DeploymentMode::Wsl => directory.join("locale"),
                app::DeploymentMode::MacOsBundle => {
                    directory.join("..").join("Resources").join("locale")
                }
            })
        })
        .unwrap_or_default()
}
