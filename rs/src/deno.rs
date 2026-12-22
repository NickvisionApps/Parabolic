use crate::dependencies;
use std::path::PathBuf;

pub fn executable_path() -> PathBuf {
    let mut path = dependencies::find("deno", dependencies::SearchOption::Local);
    if path.exists() {
        return path;
    }
    path = dependencies::find("deno", dependencies::SearchOption::Global);
    if path.exists() {
        return path;
    }
    PathBuf::from("deno")
}
