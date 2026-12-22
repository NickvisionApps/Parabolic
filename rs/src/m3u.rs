use std::fs;
use std::io;
use std::path::PathBuf;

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

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn use_relative_paths(&self) -> bool {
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
        fs::write(path, &self.content)
    }
}
