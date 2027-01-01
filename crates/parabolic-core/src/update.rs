use crate::{app, config::Configure, dependencies, network, process::CancellationToken};
use reqwest::header;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    time::Duration,
};
use tempfile::NamedTempFile;

pub type ProgressCallback = dyn Fn(u64);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the cache directory could not be determined")]
    CacheDirectory,
    #[error("the operation was cancelled")]
    Cancelled,
    #[error("the downloaded update does not match its checksum")]
    DigestMismatch,
    #[error("the repository name is invalid")]
    InvalidRepository,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("the release asset has no sha256 digest")]
    MissingDigest,
    #[error(transparent)]
    Network(#[from] network::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("the repository owner is not a known component")]
    UnknownComponent,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Asset {
    browser_download_url: String,
    digest: Option<String>,
    name: String,
}

#[derive(Debug, Clone)]
pub struct Info {
    asset_digest: String,
    asset_name: String,
    asset_url: String,
    changelog: String,
    component: app::Component,
    is_prerelease: bool,
    release_url: String,
    version: Version,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    allow_preview_updates: bool,
    automatically_check_for_updates: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Release {
    assets: Vec<Asset>,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    tag_name: String,
}

impl Asset {
    fn browser_download_url(&self) -> &str {
        &self.browser_download_url
    }

    fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl Info {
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

    pub fn component(&self) -> app::Component {
        self.component
    }

    pub fn is_prerelease(&self) -> bool {
        self.is_prerelease
    }

    pub fn release_url(&self) -> &str {
        &self.release_url
    }

    pub fn version(&self) -> &Version {
        &self.version
    }
}

impl Options {
    pub fn allow_preview_updates(&self) -> bool {
        self.allow_preview_updates
    }

    pub fn set_allow_preview_updates(&mut self, value: bool) {
        self.allow_preview_updates = value;
    }

    pub fn automatically_check_for_updates(&self) -> bool {
        self.automatically_check_for_updates
    }

    pub fn set_automatically_check_for_updates(&mut self, value: bool) {
        self.automatically_check_for_updates = value;
    }
}

impl Configure for Options {
    const KEY: &str = "update_options";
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
    fn assets(&self) -> &[Asset] {
        &self.assets
    }

    fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    fn draft(&self) -> bool {
        self.draft
    }

    fn prerelease(&self) -> bool {
        self.prerelease
    }

    fn tag_name(&self) -> &str {
        &self.tag_name
    }
}

pub fn check_for_updates(
    owner: &str,
    repository: &str,
    asset_name: &str,
    allow_previews: bool,
    preview_channel: bool,
) -> Result<Option<Info>, Error> {
    if [owner, repository].into_iter().any(|name| {
        matches!(name, "" | "." | "..")
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    }) {
        return Err(Error::InvalidRepository);
    }
    let component = match owner {
        app::REPO_OWNER => app::Component::App,
        "denoland" => app::Component::Deno,
        "yt-dlp" => app::Component::Ytdlp,
        _ => return Err(Error::UnknownComponent),
    };
    let directory = dirs::cache_dir()
        .ok_or(Error::CacheDirectory)?
        .join(owner)
        .join(repository);
    let cache = directory.join("releases-v2.json");
    let releases = match fs::metadata(&cache)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|time| {
            time.elapsed()
                .is_ok_and(|age| age < Duration::from_hours(12))
        })
        .then(|| fs::read(&cache).ok())
        .flatten()
        .and_then(|bytes| serde_json::from_slice::<Vec<Release>>(&bytes).ok())
    {
        Some(releases) => releases,
        None => {
            let bytes = network::blocking_http_client()?
                .get(format!(
                    "https://api.github.com/repos/{owner}/{repository}/releases?per_page=50"
                ))
                .header(header::ACCEPT, "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2026-03-10")
                .send()?
                .error_for_status()?
                .bytes()?;
            let releases: Vec<Release> = serde_json::from_slice(&bytes)?;
            fs::create_dir_all(&directory)?;
            let mut temporary = NamedTempFile::new_in(&directory)?;
            temporary.write_all(&bytes)?;
            temporary.persist(&cache).map_err(|error| error.error)?;
            releases
        }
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
        Ok(Some(Info {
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
            release_url: format!(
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
    update: &Info,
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
    let mut buffer = [0; 65536];
    let total = response.content_length().unwrap_or_default();
    loop {
        if cancellation_token.is_cancelled() {
            return Err(Error::Cancelled);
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
    if hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        != update.asset_digest()
    {
        return Err(Error::DigestMismatch);
    }
    Ok(temporary)
}
