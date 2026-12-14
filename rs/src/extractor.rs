use crate::cookies;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(alias = "CookiesBrowser")]
    cookies_browser: cookies::Browser,
    #[serde(alias = "CookiesPath")]
    cookies_path: PathBuf,
    #[serde(alias = "ProxyUrl")]
    proxy_url: String,
    #[serde(alias = "SpeedLimit")]
    speed_limit: Option<i32>,
    #[serde(alias = "TranslateMetadataAndChapters")]
    translate_metadata_and_chapters: bool,
    #[serde(alias = "UsePartFiles")]
    use_part_files: bool,
    #[serde(rename = "youTubeSponsorBlock", alias = "YouTubeSponsorBlock")]
    youtube_sponsor_block: bool,
}

impl Options {
    pub fn cookies_browser(&self) -> &cookies::Browser {
        &self.cookies_browser
    }

    pub fn set_cookies_browser(&mut self, value: cookies::Browser) {
        self.cookies_browser = value;
    }

    pub fn cookies_path(&self) -> &Path {
        &self.cookies_path
    }

    pub fn set_cookies_path(&mut self, value: impl Into<PathBuf>) {
        self.cookies_path = value.into();
    }

    pub fn proxy_url(&self) -> &str {
        &self.proxy_url
    }

    pub fn set_proxy_url(&mut self, value: impl Into<String>) {
        self.proxy_url = value.into();
    }

    pub fn speed_limit(&self) -> Option<i32> {
        self.speed_limit
    }

    pub fn set_speed_limit(&mut self, value: Option<i32>) {
        self.speed_limit = value.filter(|value| (512..=10240).contains(value));
    }

    pub fn translate_metadata_and_chapters(&self) -> bool {
        self.translate_metadata_and_chapters
    }

    pub fn set_translate_metadata_and_chapters(&mut self, value: bool) {
        self.translate_metadata_and_chapters = value;
    }

    pub fn use_part_files(&self) -> bool {
        self.use_part_files
    }

    pub fn set_use_part_files(&mut self, value: bool) {
        self.use_part_files = value;
    }

    pub fn youtube_sponsor_block(&self) -> bool {
        self.youtube_sponsor_block
    }

    pub fn set_youtube_sponsor_block(&mut self, value: bool) {
        self.youtube_sponsor_block = value;
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            cookies_browser: cookies::Browser::None,
            cookies_path: PathBuf::default(),
            proxy_url: String::new(),
            speed_limit: None,
            translate_metadata_and_chapters: true,
            use_part_files: true,
            youtube_sponsor_block: false,
        }
    }
}
