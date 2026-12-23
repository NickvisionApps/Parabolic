use crate::{config, info};
use gettext::Catalog;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fmt::Display,
    fs::{File, read_dir},
    iter,
    path::PathBuf,
};

pub const FOLLOW_SYSTEM_LANGUAGE: &str = "C";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(rename = "translationLanguage", alias = "TranslationLanguage")]
    language: String,
}

#[derive(Debug)]
pub struct Translator {
    available_languages: Vec<String>,
    catalog: Catalog,
    language: String,
    locale_dir: PathBuf,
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

impl Default for Options {
    fn default() -> Self {
        Self {
            language: FOLLOW_SYSTEM_LANGUAGE.to_owned(),
        }
    }
}

impl Translator {
    pub async fn new() -> Result<Self, Error> {
        Self::with_locale_dir(
            env::current_exe()
                .ok()
                .and_then(|path| {
                    path.parent()
                        .map(|directory| match *info::APP_DEPLOYMENT_MODE {
                            info::DeploymentMode::AppImage | info::DeploymentMode::Flatpak => {
                                directory.join("..").join("share").join("locale")
                            }
                            info::DeploymentMode::Local | info::DeploymentMode::Wsl => {
                                directory.join("locale")
                            }
                            info::DeploymentMode::MacOsBundle => {
                                directory.join("..").join("Resources").join("locale")
                            }
                        })
                })
                .unwrap_or_default(),
        )
        .await
    }

    pub async fn with_locale_dir(locale_dir: impl Into<PathBuf>) -> Result<Self, Error> {
        let locale_dir = locale_dir.into();
        let mut available_languages = vec!["en_US".to_owned()];
        if let Ok(entries) = read_dir(&locale_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && path
                        .join("LC_MESSAGES")
                        .join(format!("{}.mo", info::APP_SHORT_NAME.to_lowercase()))
                        .exists()
                    && let Some(name) = path.file_name().and_then(|name| name.to_str())
                    && !available_languages.iter().any(|language| language == name)
                {
                    available_languages.push(name.to_owned());
                }
            }
        }
        available_languages.sort();
        let mut translator = Self {
            available_languages,
            catalog: Catalog::empty(),
            language: "en_US".to_owned(),
            locale_dir,
        };
        translator.reload().await?;
        Ok(translator)
    }

    pub fn _f(&self, msgid: &str, args: &[&dyn Display]) -> String {
        Self::format(self.catalog.gettext(msgid), args)
    }

    pub fn _fn(
        &self,
        msgid: &str,
        msgid_plural: &str,
        n: impl Into<u64>,
        args: &[&dyn Display],
    ) -> String {
        Self::format(self.catalog.ngettext(msgid, msgid_plural, n.into()), args)
    }

    pub fn _fp(&self, msgctxt: &str, msgid: &str, args: &[&dyn Display]) -> String {
        Self::format(self.catalog.pgettext(msgctxt, msgid), args)
    }

    pub fn _fpn(
        &self,
        msgctxt: &str,
        msgid: &str,
        msgid_plural: &str,
        n: impl Into<u64>,
        args: &[&dyn Display],
    ) -> String {
        Self::format(
            self.catalog
                .npgettext(msgctxt, msgid, msgid_plural, n.into()),
            args,
        )
    }

    pub fn _g<'a>(&'a self, msgid: &'a str) -> &'a str {
        self.catalog.gettext(msgid)
    }

    pub fn _n<'a>(&'a self, msgid: &'a str, msgid_plural: &'a str, n: impl Into<u64>) -> &'a str {
        self.catalog.ngettext(msgid, msgid_plural, n.into())
    }

    pub fn _p<'a>(&'a self, msgctxt: &'a str, msgid: &'a str) -> &'a str {
        self.catalog.pgettext(msgctxt, msgid)
    }

    pub fn _pn<'a>(
        &'a self,
        msgctxt: &'a str,
        msgid: &'a str,
        msgid_plural: &'a str,
        n: impl Into<u64>,
    ) -> &'a str {
        self.catalog
            .npgettext(msgctxt, msgid, msgid_plural, n.into())
    }

    pub fn available_languages(&self) -> &[String] {
        &self.available_languages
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
                (Some(fill), Some(align @ ('<' | '^' | '>'))) => {
                    (fill, Some(align), chars.as_str())
                }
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

    pub fn language(&self) -> &str {
        &self.language
    }

    fn normalize_language(language: &str) -> String {
        let language = language
            .split(['.', '@'])
            .next()
            .unwrap_or_default()
            .replace('-', "_");
        if language.is_empty() || language == FOLLOW_SYSTEM_LANGUAGE || language == "POSIX" {
            "en_US".to_owned()
        } else {
            language
        }
    }

    pub async fn reload(&mut self) -> Result<(), Error> {
        let options = config::translation_options().await?;
        let mut language = if options.language() == FOLLOW_SYSTEM_LANGUAGE {
            Self::normalize_language(
                &["LC_ALL", "LC_MESSAGES", "LANG"]
                    .iter()
                    .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
                    .or_else(sys_locale::get_locale)
                    .unwrap_or_default(),
            )
        } else {
            Self::normalize_language(options.language())
        };
        if language != "en_US" && !self.available_languages.contains(&language) {
            language = match language.split_once('_') {
                Some((base, _)) if self.available_languages.iter().any(|l| l == base) => {
                    base.to_owned()
                }
                _ => "en_US".to_owned(),
            };
        }
        if language != self.language {
            self.catalog = if language == "en_US" {
                Catalog::empty()
            } else {
                File::open(
                    self.locale_dir
                        .join(&language)
                        .join("LC_MESSAGES")
                        .join(format!("{}.mo", info::APP_SHORT_NAME.to_lowercase())),
                )
                .ok()
                .and_then(|file| Catalog::parse(file).ok())
                .unwrap_or_else(Catalog::empty)
            };
        }
        self.language = language;
        Ok(())
    }
}

pub fn is_youtube_supported_language(language: &str) -> bool {
    [
        "af", "am", "ar", "as", "az", "be", "bg", "bn", "bs", "ca", "cs", "da", "de", "el", "en",
        "en-GB", "en-IN", "es", "es-419", "es-US", "et", "eu", "fa", "fi", "fil", "fr", "fr-CA",
        "gl", "gu", "hi", "hr", "hu", "hy", "id", "is", "it", "iw", "ja", "ka", "kk", "km", "kn",
        "ko", "ky", "lo", "lt", "lv", "mk", "ml", "mn", "mr", "ms", "my", "ne", "nl", "no", "or",
        "pa", "pl", "pt", "pt-PT", "ro", "ru", "si", "sk", "sl", "sq", "sr", "sr-Latn", "sv", "sw",
        "ta", "te", "th", "tr", "uk", "ur", "uz", "vi", "zh-CN", "zh-HK", "zh-TW", "zu",
    ]
    .contains(&language)
}
