use crate::download;
use std::{io, path::PathBuf};
use tokio::fs;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("generic file types do not have a known extension before download")]
    InvalidFileType,
    #[error("invalid playlist entry path: {}", .0.display())]
    InvalidPath(PathBuf),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("multiple playlist entries could not be added: {0:?}")]
    Multiple(Vec<Error>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M3uFile {
    content: String,
    title: String,
    use_relative_paths: bool,
}

impl M3uFile {
    pub fn new(title: impl Into<String>, use_relative_paths: bool) -> Self {
        let title = title.into();
        Self {
            content: if title.is_empty() {
                "#EXTM3U\n".to_owned()
            } else {
                format!("#EXTM3U\n#PLAYLIST:{title}\n")
            },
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
                .map_err(|_| Error::InvalidPath(path.clone()))?
        } else {
            &path
        };
        self.content.push_str(
            path.to_str()
                .ok_or_else(|| Error::InvalidPath(path.to_path_buf()))?,
        );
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

    pub fn use_relative_paths(&self) -> bool {
        self.use_relative_paths
    }

    pub async fn write(&self, path: impl Into<PathBuf>) -> Result<(), Error> {
        let mut path = path.into();
        if !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("m3u"))
        {
            path.add_extension("m3u");
        }
        fs::write(path, &self.content).await?;
        Ok(())
    }
}
