use crate::{
    app, dependencies, network,
    process::{self, CancellationToken},
    translation,
};
use parabolic_macros::{Configure, HumanError};
use reqwest::header;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt::{self, Write as _},
    fs,
    io::{self, Read, Write},
    path::Path,
    time::Duration,
};
use tempfile::NamedTempFile;

pub type ProgressCallback = dyn Fn(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    App,
    Deno,
    Ytdlp,
}

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "UPD")]
pub enum Error {
    #[error("the cache directory could not be determined")]
    #[human(code = 1, description = translation::_g("The folder for temporary files could not be found."))]
    CacheDirectory,
    #[error("the data directory could not be determined")]
    #[human(code = 2, description = translation::_g("The folder for app data could not be found."))]
    DataDirectory,
    #[error("the downloaded update does not match its checksum")]
    #[human(code = 3, description = translation::_g("The downloaded update is damaged. Try again."))]
    DigestMismatch,
    #[error("the repository name is invalid")]
    #[human(code = 4, description = translation::_g("Updates could not be looked up."))]
    InvalidRepository,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("the release asset has no sha256 digest")]
    #[human(code = 5, description = translation::_g("The update cannot be checked for damage, so it was not used."))]
    MissingDigest,
    #[error(transparent)]
    Network(#[from] network::Error),
    #[error(transparent)]
    Process(#[from] process::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct GithubAsset {
    browser_download_url: String,
    digest: Option<String>,
    name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct GithubRelease {
    assets: Vec<GithubAsset>,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    tag_name: String,
}

#[derive(Debug, Serialize, Deserialize, Configure)]
#[serde(default, rename_all = "camelCase")]
#[configure(key = "update_options")]
pub struct Options {
    allow_preview_updates: bool,
    automatically_check_for_updates: bool,
}

#[derive(Debug, Clone)]
pub struct Release {
    asset_digest: String,
    asset_name: String,
    asset_url: String,
    changelog: String,
    component: Component,
    is_prerelease: bool,
    url: String,
    version: Version,
}

impl fmt::Display for Component {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::App => f.write_str(&translation::_p("AppName", "Parabolic")),
            Self::Deno => f.write_str("Deno"),
            Self::Ytdlp => f.write_str("yt-dlp"),
        }
    }
}

impl GithubAsset {
    pub fn browser_download_url(&self) -> &str {
        &self.browser_download_url
    }

    pub fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl GithubRelease {
    pub fn assets(&self) -> &[GithubAsset] {
        &self.assets
    }

    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    pub const fn draft(&self) -> bool {
        self.draft
    }

    pub const fn prerelease(&self) -> bool {
        self.prerelease
    }

    pub fn tag_name(&self) -> &str {
        &self.tag_name
    }
}

impl Options {
    pub const fn allow_preview_updates(&self) -> bool {
        self.allow_preview_updates
    }

    pub const fn set_allow_preview_updates(&mut self, value: bool) {
        self.allow_preview_updates = value;
    }

    pub const fn automatically_check_for_updates(&self) -> bool {
        self.automatically_check_for_updates
    }

    pub const fn set_automatically_check_for_updates(&mut self, value: bool) {
        self.automatically_check_for_updates = value;
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            allow_preview_updates: false,
            automatically_check_for_updates: true,
        }
    }
}

impl Release {
    pub fn asset_digest(&self) -> &str {
        &self.asset_digest
    }

    pub fn asset_name(&self) -> &str {
        &self.asset_name
    }

    pub fn asset_url(&self) -> &str {
        &self.asset_url
    }

    pub fn changelog(&self) -> &str {
        &self.changelog
    }

    pub fn set_changelog(&mut self, value: impl Into<String>) {
        self.changelog = value.into();
    }

    pub const fn component(&self) -> Component {
        self.component
    }

    pub const fn is_prerelease(&self) -> bool {
        self.is_prerelease
    }

    pub fn release_url(&self) -> &str {
        &self.url
    }

    pub fn title(&self) -> String {
        if self.is_prerelease {
            return translation::_f("{0} (Preview)", &[&self.component]);
        }
        self.component.to_string()
    }

    pub const fn version(&self) -> &Version {
        &self.version
    }
}

pub fn check_for_updates(
    owner: &str,
    repository: &str,
    asset_name: &str,
    allow_previews: bool,
    preview_channel: bool,
) -> Result<Option<Release>, Error> {
    if ![owner, repository].into_iter().all(|name| {
        !matches!(name, "" | "." | "..")
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    }) {
        return Err(Error::InvalidRepository);
    }
    let component = match owner {
        app::REPO_OWNER => Component::App,
        "denoland" => Component::Deno,
        "yt-dlp" => Component::Ytdlp,
        _ => return Err(Error::InvalidRepository),
    };
    let directory = dirs::cache_dir()
        .ok_or(Error::CacheDirectory)?
        .join(owner)
        .join(repository);
    let cache = directory.join("releases-v2.json");
    let releases: Vec<GithubRelease> = if let Ok(modified) =
        fs::metadata(&cache).and_then(|metadata| metadata.modified())
        && modified
            .elapsed()
            .is_ok_and(|age| age < Duration::from_hours(12))
        && let Ok(bytes) = fs::read(&cache)
        && let Ok(releases) = serde_json::from_slice(&bytes)
    {
        releases
    } else {
        let bytes = network::blocking_http_client()?
            .get(format!(
                "https://api.github.com/repos/{owner}/{repository}/releases?per_page=50"
            ))
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2026-03-10")
            .send()?
            .error_for_status()?
            .bytes()?;
        let releases = serde_json::from_slice(&bytes)?;
        fs::create_dir_all(&directory)?;
        let mut temporary = NamedTempFile::new_in(&directory)?;
        temporary.write_all(&bytes)?;
        temporary.persist(&cache).map_err(|error| error.error)?;
        releases
    };
    let latest = releases
        .into_iter()
        .filter(|release| !release.draft() && (allow_previews || !release.prerelease()))
        .filter_map(|release| {
            let asset = release
                .assets()
                .iter()
                .find(|asset| asset.name().eq_ignore_ascii_case(asset_name))?
                .clone();
            let version = dependencies::parse_version(release.tag_name()).ok()?;
            Some((version, release, asset))
        })
        .reduce(|best, next| {
            if next.0.cmp_precedence(&best.0).is_gt() {
                next
            } else {
                best
            }
        });
    if let Some((version, release, asset)) = latest {
        Ok(Some(Release {
            asset_digest: asset
                .digest()
                .and_then(|digest| digest.strip_prefix("sha256:"))
                .filter(|digest| !digest.is_empty())
                .ok_or(Error::MissingDigest)?
                .to_lowercase(),
            asset_name: asset.name().to_owned(),
            asset_url: asset.browser_download_url().to_owned(),
            changelog: release.body().unwrap_or_default().to_owned(),
            component,
            is_prerelease: release.prerelease() || preview_channel,
            url: format!(
                "https://github.com/{owner}/{repository}/releases/tag/{}",
                release.tag_name()
            ),
            version,
        }))
    } else {
        Ok(None)
    }
}

pub fn download_update(
    update: &Release,
    directory: &Path,
    progress: &ProgressCallback,
    cancellation_token: &CancellationToken,
) -> Result<NamedTempFile, Error> {
    fs::create_dir_all(directory)?;
    let mut temporary = NamedTempFile::new_in(directory)?;
    let mut response = network::blocking_http_client()?
        .get(update.asset_url())
        .header(header::ACCEPT, "application/octet-stream")
        .send()?
        .error_for_status()?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0;
    let mut percent = 0;
    let mut buffer = vec![0; 65536];
    let total = response.content_length().unwrap_or_default();
    loop {
        if cancellation_token.is_cancelled() {
            return Err(process::Error::Cancelled.into());
        }
        let bytes_read = response.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        temporary.write_all(&buffer[..bytes_read])?;
        hasher.update(&buffer[..bytes_read]);
        downloaded += bytes_read as u64;
        if let Some(value) = (downloaded * 100).checked_div(total)
            && value != percent
        {
            percent = value;
            progress(value);
        }
    }
    let mut digest = String::new();
    for byte in &hasher.finalize() {
        write!(digest, "{byte:02x}").ok();
    }
    if digest != update.asset_digest() {
        return Err(Error::DigestMismatch);
    }
    Ok(temporary)
}
