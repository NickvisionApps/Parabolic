use crate::network;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct Item {
    suggested_filename: String,
    suggested_save_folder: PathBuf,
    url: String,
}

impl Item {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            suggested_filename: String::new(),
            suggested_save_folder: PathBuf::new(),
            url: url.into(),
        }
    }

    pub fn suggested_filename(&self) -> &str {
        &self.suggested_filename
    }

    pub fn set_suggested_filename(&mut self, value: impl Into<String>) {
        self.suggested_filename = value.into();
    }

    pub fn suggested_save_folder(&self) -> &Path {
        &self.suggested_save_folder
    }

    pub fn set_suggested_save_folder(&mut self, value: impl Into<PathBuf>) {
        self.suggested_save_folder = value.into();
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

pub fn read_file(path: impl AsRef<Path>) -> Vec<Item> {
    let path = path.as_ref();
    if !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
    {
        return Vec::new();
    }
    let mut items = Vec::new();
    for line in fs::read_to_string(path)
        .unwrap_or_default()
        .trim_start_matches('\u{feff}')
        .lines()
    {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() > 3 {
            continue;
        }
        let Some(url) = network::normalize_url(fields[0]) else {
            continue;
        };
        let mut item = Item::new(url);
        if let Some(save_folder) = fields
            .get(1)
            .map(|field| field.trim().trim_matches('"').trim())
        {
            let save_folder = match save_folder.strip_prefix('~') {
                Some(rest) => {
                    let mut home = dirs::home_dir().unwrap_or_default().into_os_string();
                    home.push(rest);
                    PathBuf::from(home)
                }
                None => PathBuf::from(save_folder),
            };
            if save_folder.has_root() {
                item.set_suggested_save_folder(save_folder);
            }
        }
        if let Some(filename) = fields
            .get(2)
            .map(|field| field.trim().trim_matches('"').trim())
            && !filename.is_empty()
        {
            item.set_suggested_filename(filename);
        }
        items.push(item);
    }
    items
}
