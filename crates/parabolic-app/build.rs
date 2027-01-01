use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "windows")]
fn bundle_windows_resources(root: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let ico = root
        .join("resources")
        .join(if env!("CARGO_PKG_VERSION_PRE").is_empty() {
            "org.nickvision.tubeconverter.ico"
        } else {
            "org.nickvision.tubeconverter-devel.ico"
        });
    println!("cargo:rerun-if-changed={}", ico.display());
    fs::copy(&ico, output.join("icon.ico"))?;
    winresource::WindowsResource::new()
        .set_icon(&ico.to_string_lossy())
        .set("FileDescription", "Nickvision Parabolic")
        .set("ProductName", "Nickvision Parabolic")
        .compile()?;
    windows_reactor_setup::as_self_contained();
    Ok(())
}

#[cfg(target_os = "linux")]
fn compile_gresource(root: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let resources = root.join("resources");
    let linux = resources.join("linux");
    for path in [
        &linux.join("icons"),
        &linux.join("org.nickvision.tubeconverter.gresource.xml"),
        &resources.join("org.nickvision.tubeconverter.svg"),
        &resources.join("org.nickvision.tubeconverter-devel.svg"),
        &resources.join("org.nickvision.tubeconverter-symbolic.svg"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    run(Command::new("glib-compile-resources")
        .arg("--sourcedir")
        .arg(linux.join("icons"))
        .arg("--target")
        .arg(output.join("org.nickvision.tubeconverter.gresource"))
        .arg(linux.join("org.nickvision.tubeconverter.gresource.xml")))
}

fn compile_translations(
    root: &Path,
    po: &Path,
    out: &Path,
    output: &Path,
) -> Result<(), Box<dyn Error>> {
    let new_template = out.join("parabolic.pot");
    let mut sources: Vec<_> = files(&root.join("crates"))?
        .into_iter()
        .filter_map(|path| path.strip_prefix(root).ok().map(Path::to_owned))
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "rs")
                && path.iter().any(|part| part == "src")
        })
        .collect();
    sources.sort();
    let copies = out.join("sources");
    for path in &sources {
        let copy = copies.join(path);
        if let Some(parent) = copy.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(
            copy,
            fs::read_to_string(root.join(path))?
                .replace(r"\u{201C}", "\u{201C}")
                .replace(r"\u{201D}", "\u{201D}")
                .replace(r"\u{2022}", "\u{2022}")
                .replace(r"\u{2026}", "\u{2026}"),
        )?;
    }
    run(Command::new("xgettext")
        .current_dir(&copies)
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
        .arg(&new_template)
        .args(
            sources
                .iter()
                .map(|path| path.to_string_lossy().replace('\\', "/")),
        ))?;
    let template = po.join("parabolic.pot");
    let changed = messages(&fs::read_to_string(&new_template)?)
        .ne(messages(&fs::read_to_string(&template).unwrap_or_default()));
    for language in fs::read_to_string(po.join("LINGUAS"))?
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let translation = po.join(format!("{language}.po"));
        if changed {
            run(Command::new("msgmerge")
                .args(["--backup=off", "--update"])
                .arg(&translation)
                .arg(&new_template))?;
        }
        let directory = output.join("locale").join(language).join("LC_MESSAGES");
        fs::create_dir_all(&directory)?;
        run(Command::new("msgfmt")
            .arg(translation)
            .arg("--output-file")
            .arg(directory.join("parabolic.mo")))?;
    }
    if changed {
        fs::copy(new_template, template)?;
    }
    Ok(())
}

fn copy_plugins(plugins: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    for source in files(plugins)? {
        let path = source.strip_prefix(plugins)?;
        if path != Path::new("AGENTS.md") && path != Path::new("README.md") {
            let destination = output.join("plugins").join(path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&source, destination)?;
        }
    }
    Ok(())
}

fn files(directory: &Path) -> Result<Vec<PathBuf>, io::Error> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(self::files(&path)?);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let po = root.join("resources").join("po");
    let plugins = root.join("resources").join("yt-dlp-plugins");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let output = out
        .ancestors()
        .find(|directory| directory.ends_with("build"))
        .and_then(Path::parent)
        .ok_or("the cargo profile directory could not be found")?;
    for path in [&root.join("crates"), &po, &plugins] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    compile_translations(&root, &po, &out, output)?;
    copy_plugins(&plugins, output)?;
    #[cfg(target_os = "linux")]
    compile_gresource(&root, output)?;
    #[cfg(target_os = "windows")]
    bundle_windows_resources(&root, output)?;
    Ok(())
}

fn messages(template: &str) -> impl Iterator<Item = &str> {
    template
        .lines()
        .filter(|line| !line.starts_with("\"POT-Creation-Date:"))
}

fn run(command: &mut Command) -> Result<(), Box<dyn Error>> {
    if !command.status()?.success() {
        return Err(format!("{command:?} failed").into());
    }
    Ok(())
}
