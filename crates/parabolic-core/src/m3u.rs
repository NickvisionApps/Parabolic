use crate::download;
use parabolic_macros::HumanError;
use std::{fs, io, path::PathBuf};

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "M3U")]
pub enum Error {
    #[error("generic file types do not have a known extension before download")]
    #[human(code = 1, description = translation::_g("A playlist file cannot be made for this file type."))]
    InvalidFileType,
    #[error("invalid playlist entry path: {}", .0.display())]
    #[human(code = 2, description = translation::_g("A file could not be added to the playlist file."))]
    InvalidPath(PathBuf),
    #[error("multiple playlist entries could not be added: {0:?}")]
    #[human(code = 3, description = translation::_g("Some files could not be added to the playlist file."))]
    Multiple(Vec<Self>),
}

#[derive(Debug)]
pub struct M3uFile {
    content: String,
    title: String,
    use_relative_paths: bool,
}

impl M3uFile {
    pub fn new(title: impl Into<String>, use_relative_paths: bool) -> Self {
        let title = title.into();
        let content = if title.is_empty() {
            "#EXTM3U\n".to_owned()
        } else {
            format!("#EXTM3U\n#PLAYLIST:{}\n", title.replace(['\r', '\n'], " "))
        };
        Self {
            content,
            title,
            use_relative_paths,
        }
    }

    pub fn add(&mut self, entry: &download::Entry) -> Result<(), Error> {
        if entry.file_type().is_generic() {
            return Err(Error::InvalidFileType);
        }
        let path = entry.path();
        let path = if self.use_relative_paths {
            path.strip_prefix(entry.save_folder())
                .map_err(|_error| Error::InvalidPath(path.clone()))?
        } else {
            &path
        };
        let line = path
            .to_str()
            .filter(|line| !line.contains(['\r', '\n']))
            .ok_or_else(|| Error::InvalidPath(path.to_path_buf()))?;
        if line.starts_with(['#', ' ', '\t']) {
            self.content.push_str("./");
        }
        self.content.push_str(line);
        self.content.push('\n');
        Ok(())
    }

    pub fn add_all(&mut self, entries: &[download::Entry]) -> Result<(), Error> {
        let mut errors = Vec::new();
        for entry in entries {
            if let Err(error) = self.add(entry) {
                errors.push(error);
            }
        }
        match errors.len() {
            0 => Ok(()),
            1 => Err(errors.remove(0)),
            _ => Err(Error::Multiple(errors)),
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub const fn use_relative_paths(&self) -> bool {
        self.use_relative_paths
    }

    pub fn write(&self, path: impl Into<PathBuf>) -> Result<(), io::Error> {
        let mut path = path.into();
        if !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("m3u"))
        {
            path.add_extension("m3u");
        }
        fs::write(path, &self.content)?;
        Ok(())
    }
}
