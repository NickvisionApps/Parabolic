use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOption {
    Global,
    App,
    System,
    Local,
}

pub fn find(name: &str, option: SearchOption) -> Option<PathBuf> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    let mut candidates = Vec::new();
    if matches!(option, SearchOption::Global | SearchOption::App)
        && let Some(dir) = env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.to_path_buf()))
    {
        candidates.push(dir.join(&name));
    }
    if matches!(option, SearchOption::Global | SearchOption::System)
        && let Some(path) = env::var_os("PATH")
    {
        candidates.extend(env::split_paths(&path).map(|dir| dir.join(&name)));
    }
    if option == SearchOption::Local
        && let Some(dir) = dirs::data_dir()
    {
        candidates.push(dir.join(&name));
    }
    candidates.into_iter().find(|candidate| candidate.is_file())
}
