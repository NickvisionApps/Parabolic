use crate::cookies;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    cookies_browser: cookies::Browser,
    cookies_path: PathBuf,
    proxy_url: String,
    speed_limit: Option<i32>,
    translate_metadata_and_chapters: bool,
    use_part_files: bool,
    use_sponsorblock: bool,
}

impl Options {
    pub fn cookies_browser(&self) -> cookies::Browser {
        self.cookies_browser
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

    pub fn has_cookies(&self) -> bool {
        self.cookies_browser != cookies::Browser::None || self.cookies_path.is_file()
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

    pub fn use_sponsorblock(&self) -> bool {
        self.use_sponsorblock
    }

    pub fn set_use_sponsorblock(&mut self, value: bool) {
        self.use_sponsorblock = value;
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
            use_sponsorblock: false,
        }
    }
}
