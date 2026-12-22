use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    if let Some(path) = dependencies::find("deno", dependencies::SearchOption::Local) {
        return path;
    }
    if let Some(path) = dependencies::find("deno", dependencies::SearchOption::Global) {
        return path;
    }
    PathBuf::from("deno")
}
