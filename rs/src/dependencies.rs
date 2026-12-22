use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, PoisonError};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SearchOption {
    Global,
    App,
    System,
    Local,
}

pub fn find(name: &str, option: SearchOption) -> PathBuf {
    static DEPENDENCIES: LazyLock<Mutex<HashMap<(String, SearchOption), PathBuf>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    let mut dependencies = DEPENDENCIES.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (name.to_owned(), option.clone());
    if let Some(path) = dependencies.get(&key)
        && path.exists()
    {
        return path.clone();
    }
    let mut candidates = Vec::new();
    if matches!(
        option,
        SearchOption::Global | SearchOption::App
    ) && let Some(dir) = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.to_path_buf()))
    {
        candidates.push(dir.join(name));
    }
    if matches!(
        option,
        SearchOption::Global | SearchOption::System
    ) && let Some(path) = env::var_os("PATH")
    {
        candidates.extend(env::split_paths(&path).map(|dir| dir.join(name)));
    }
    if option == SearchOption::Local
        && let Some(dir) = dirs::data_dir()
    {
        candidates.push(dir.join(name));
    }
    let result = candidates
        .into_iter()
        .find(|candidate| candidate.exists())
        .unwrap_or_default();
    dependencies.insert(key, result.clone());
    result
}
