use crate::{app, config::Configure};
use gettext::Catalog;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fmt::Display,
    fs::{File, read_dir},
    iter,
    path::PathBuf,
    sync::LazyLock,
};

pub const FOLLOW_SYSTEM_LANGUAGE: &str = "C";
static CATALOG: LazyLock<(Catalog, String)> = LazyLock::new(|| {
    let requested = match Options::load() {
        Ok(options) if options.language() != FOLLOW_SYSTEM_LANGUAGE => {
            options.language().to_owned()
        }
        _ => sys_locale::get_locale().unwrap_or_default(),
    };
    let language = supported_language(&requested);
    let catalog = if language == "en-US" {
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
    (catalog, language)
});

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    language: String,
}

#[derive(Debug)]
struct Placeholder {
    align: Option<char>,
    fill: char,
    position: Option<usize>,
    precision: Option<usize>,
    sign: bool,
    width: usize,
    zero: bool,
}

impl Options {
    pub fn new(language: impl Into<String>) -> Self {
        let mut this = Self::default();
        this.set_language(language);
        this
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
}

impl Default for Options {
    fn default() -> Self {
        Self {
            language: FOLLOW_SYSTEM_LANGUAGE.to_owned(),
        }
    }
}

impl Placeholder {
    fn parse(placeholder: &str) -> Option<Self> {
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
        if !spec.strip_prefix('f').unwrap_or(spec).is_empty() {
            return None;
        }
        let position = if index.is_empty() {
            None
        } else {
            Some(index.parse().ok()?)
        };
        let width = if width.is_empty() {
            0
        } else {
            width.parse().ok()?
        };
        Some(Self {
            align,
            fill,
            position,
            precision: precision.map(str::parse).transpose().ok()?,
            sign,
            width,
            zero,
        })
    }

    pub fn position(&self) -> Option<usize> {
        self.position
    }

    fn write(&self, arg: &dyn Display, result: &mut String) {
        let mut value = match self.precision {
            Some(precision) => format!("{:.*}", precision, arg),
            None => arg.to_string(),
        };
        let numeric = value.parse::<f64>().is_ok();
        if self.sign && numeric && !value.starts_with('-') {
            value.insert(0, '+');
        }
        let padding = self.width.saturating_sub(value.chars().count());
        if self.zero && numeric {
            value.insert_str(
                usize::from(value.starts_with(['+', '-'])),
                &"0".repeat(padding),
            );
            result.push_str(&value);
        } else {
            let left = match self.align.unwrap_or(if numeric { '>' } else { '<' }) {
                '>' => padding,
                '^' => padding / 2,
                _ => 0,
            };
            result.extend(iter::repeat_n(self.fill, left));
            result.push_str(&value);
            result.extend(iter::repeat_n(self.fill, padding - left));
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
    CATALOG.0.gettext(msgid).to_owned()
}

pub fn _n(msgid: &str, msgid_plural: &str, n: impl Into<u64>) -> String {
    CATALOG.0.ngettext(msgid, msgid_plural, n.into()).to_owned()
}

pub fn _p(msgctxt: &str, msgid: &str) -> String {
    CATALOG.0.pgettext(msgctxt, msgid).to_owned()
}

pub fn _pn(msgctxt: &str, msgid: &str, msgid_plural: &str, n: impl Into<u64>) -> String {
    CATALOG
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
    CATALOG.1.clone()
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
        let Some(parsed) = Placeholder::parse(placeholder) else {
            result.push('{');
            rest = &rest[1..];
            continue;
        };
        let position = match parsed.position() {
            Some(position) => position,
            None => {
                next += 1;
                next - 1
            }
        };
        rest = after;
        let Some(arg) = args.get(position) else {
            result.push('{');
            result.push_str(placeholder);
            result.push('}');
            continue;
        };
        parsed.write(*arg, &mut result);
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

fn supported_language(language: &str) -> String {
    let base = language.split('-').next().unwrap_or_default();
    let alias = match base {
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
    };
    [language, alias]
        .into_iter()
        .find(|code| available_languages().iter().any(|l| l == code))
        .unwrap_or("en-US")
        .to_owned()
}
