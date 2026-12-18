use gettext::Catalog;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub const FOLLOW_SYSTEM_LANGUAGE: &str = "C";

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
    domain_name: String,
    language: String,
    locale_dir: PathBuf,
}

impl Options {
    pub fn new(language: impl Into<String>) -> Self {
        let language = language.into();
        Self {
            language: if !language.is_empty() {
                language
            } else {
                FOLLOW_SYSTEM_LANGUAGE.to_owned()
            },
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_language(&mut self, value: impl Into<String>) {
        let value = value.into();
        self.language = if !value.is_empty() {
            value
        } else {
            FOLLOW_SYSTEM_LANGUAGE.to_owned()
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
    pub fn new(app_short_name: &str) -> Self {
        Self::with_locale_dir(
            app_short_name,
            env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_default()
                .join("locale"),
        )
    }

    pub fn with_locale_dir(app_short_name: &str, locale_dir: impl Into<PathBuf>) -> Self {
        let domain_name = app_short_name.to_lowercase();
        let locale_dir = locale_dir.into();
        let mut available_languages = vec!["en_US".to_owned()];
        if let Ok(entries) = fs::read_dir(&locale_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && path
                        .join("LC_MESSAGES")
                        .join(format!("{}.mo", domain_name))
                        .exists()
                    && let Some(name) = path.file_name().and_then(|name| name.to_str())
                    && !available_languages.iter().any(|language| language == name)
                {
                    available_languages.push(name.to_owned());
                }
            }
        }
        available_languages.sort();
        Self {
            available_languages,
            catalog: Catalog::empty(),
            domain_name,
            language: "en_US".to_owned(),
            locale_dir,
        }
    }

    pub fn available_languages(&self) -> &[String] {
        &self.available_languages
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn set_options(&mut self, options: &Options) {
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
                        .join(format!("{}.mo", self.domain_name)),
                )
                .ok()
                .and_then(|file| Catalog::parse(file).ok())
                .unwrap_or_else(Catalog::empty)
            };
        }
        self.language = language;
    }

    pub fn _g<'a>(&'a self, msgid: &'a str) -> &'a str {
        self.catalog.gettext(msgid)
    }

    pub fn _f(&self, msgid: &str, args: &[impl AsRef<str>]) -> String {
        Self::format(self.catalog.gettext(msgid), args)
    }

    pub fn _n<'a>(&'a self, msgid: &'a str, msgid_plural: &'a str, n: impl Into<u64>) -> &'a str {
        self.catalog.ngettext(msgid, msgid_plural, n.into())
    }

    pub fn _fn(
        &self,
        msgid: &str,
        msgid_plural: &str,
        n: impl Into<u64>,
        args: &[impl AsRef<str>],
    ) -> String {
        Self::format(self.catalog.ngettext(msgid, msgid_plural, n.into()), args)
    }

    pub fn _p<'a>(&'a self, msgctxt: &'a str, msgid: &'a str) -> &'a str {
        self.catalog.pgettext(msgctxt, msgid)
    }

    pub fn _fp(&self, msgctxt: &str, msgid: &str, args: &[impl AsRef<str>]) -> String {
        Self::format(self.catalog.pgettext(msgctxt, msgid), args)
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

    pub fn _fpn(
        &self,
        msgctxt: &str,
        msgid: &str,
        msgid_plural: &str,
        n: impl Into<u64>,
        args: &[impl AsRef<str>],
    ) -> String {
        Self::format(
            self.catalog
                .npgettext(msgctxt, msgid, msgid_plural, n.into()),
            args,
        )
    }

    fn format(s: &str, args: &[impl AsRef<str>]) -> String {
        let mut result = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();
        let mut next = 0;
        while let Some(c) = chars.next() {
            if c != '{' {
                result.push(c);
                continue;
            }
            let mut index = String::new();
            while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                index.push(digit);
            }
            if chars.next_if_eq(&'}').is_none() {
                result.push('{');
                result.push_str(&index);
                continue;
            }
            let arg = if index.is_empty() {
                next += 1;
                args.get(next - 1)
            } else {
                index.parse::<usize>().ok().and_then(|i| args.get(i))
            };
            match arg {
                Some(arg) => result.push_str(arg.as_ref()),
                None => {
                    result.push('{');
                    result.push_str(&index);
                    result.push('}');
                }
            }
        }
        result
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
