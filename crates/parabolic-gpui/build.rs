use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let po = root.join("resources").join("po");
    let plugins = root.join("resources").join("yt-dlp-plugins");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("the OUT_DIR variable is not set"));
    let output = out
        .ancestors()
        .find(|directory| directory.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .expect("the cargo profile directory could not be found")
        .to_path_buf();
    println!("cargo:rerun-if-changed={}", root.join("crates").display());
    println!("cargo:rerun-if-changed={}", po.display());
    println!("cargo:rerun-if-changed={}", plugins.display());
    let mut sources = Vec::new();
    let mut directories = vec![PathBuf::from("crates")];
    while let Some(directory) = directories.pop() {
        for entry in
            fs::read_dir(root.join(&directory)).expect("the source directory could not be read")
        {
            let path = directory.join(
                entry
                    .expect("the source entry could not be read")
                    .file_name(),
            );
            if root.join(&path).is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && path
                    .components()
                    .any(|component| component.as_os_str() == "src")
            {
                sources.push(path);
            }
        }
    }
    sources.sort();
    assert!(
        Command::new("xgettext")
            .current_dir(&root)
            .args([
                "--from-code=utf-8",
                "--language=C++",
                "--force-po",
                "--width=80",
                "--keyword=_g",
                "--keyword=_n:1,2",
                "--keyword=_p:1c,2",
                "--keyword=_pn:1c,2,3",
                "--keyword=_f",
                "--keyword=_fn:1,2",
                "--keyword=_fp:1c,2",
                "--keyword=_fpn:1c,2,3",
            ])
            .arg("--output")
            .arg(out.join("parabolic.pot"))
            .args(&sources)
            .status()
            .expect("xgettext could not be run")
            .success(),
        "xgettext failed"
    );
    let changed = fs::read_to_string(out.join("parabolic.pot"))
        .expect("the generated template could not be read")
        .lines()
        .filter(|line| !line.starts_with("\"POT-Creation-Date:"))
        .ne(fs::read_to_string(po.join("parabolic.pot"))
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.starts_with("\"POT-Creation-Date:")));
    if changed {
        fs::copy(out.join("parabolic.pot"), po.join("parabolic.pot"))
            .expect("the template could not be copied");
    }
    for language in fs::read_to_string(po.join("LINGUAS"))
        .expect("the LINGUAS file could not be read")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if changed {
            assert!(
                Command::new("msgmerge")
                    .args(["--backup=off", "--update"])
                    .arg(po.join(format!("{language}.po")))
                    .arg(po.join("parabolic.pot"))
                    .status()
                    .expect("msgmerge could not be run")
                    .success(),
                "msgmerge failed for {language}"
            );
        }
        let directory = output.join("locale").join(language).join("LC_MESSAGES");
        fs::create_dir_all(&directory).expect("the locale directory could not be created");
        assert!(
            Command::new("msgfmt")
                .arg(po.join(format!("{language}.po")))
                .arg("--output-file")
                .arg(directory.join("parabolic.mo"))
                .status()
                .expect("msgfmt could not be run")
                .success(),
            "msgfmt failed for {language}"
        );
    }
    let mut directories = vec![PathBuf::new()];
    while let Some(directory) = directories.pop() {
        fs::create_dir_all(output.join("plugins").join(&directory))
            .expect("the plugins directory could not be created");
        for entry in
            fs::read_dir(plugins.join(&directory)).expect("the plugins directory could not be read")
        {
            let path = directory.join(
                entry
                    .expect("the plugins entry could not be read")
                    .file_name(),
            );
            if plugins.join(&path).is_dir() {
                directories.push(path);
            } else if path != Path::new("README.md") {
                fs::copy(plugins.join(&path), output.join("plugins").join(&path))
                    .expect("the plugin could not be copied");
            }
        }
    }
}
