use crate::info;
use reqwest::header;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{fs, io::AsyncWriteExt};

const USER_AGENT: &str = "NickvisionParabolic-Updater";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the downloaded update does not match its checksum")]
    DigestMismatch,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Asset {
    browser_download_url: String,
    digest: Option<String>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    asset_digest: String,
    asset_name: String,
    asset_url: String,
    changelog: String,
    is_prerelease: bool,
    version: Version,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(alias = "AllowPreviewUpdates")]
    allow_preview_updates: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Release {
    assets: Vec<Asset>,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    tag_name: String,
}

#[derive(Debug, Clone)]
pub struct Updater {
    options: Options,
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

    pub fn is_prerelease(&self) -> bool {
        self.is_prerelease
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
}

impl Updater {
    pub fn new(options: Options) -> Self {
        Self { options }
    }

    pub async fn check_for_updates(&self) -> Result<Option<Info>, Error> {
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        const ASSET_NAME: &str = "NickvisionParabolic-arm64.AppImage";
        #[cfg(all(target_os = "linux", not(target_arch = "aarch64")))]
        const ASSET_NAME: &str = "NickvisionParabolic-x64.AppImage";
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        const ASSET_NAME: &str = "NickvisionParabolic-arm64.dmg";
        #[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
        const ASSET_NAME: &str = "NickvisionParabolic-x64.dmg";
        #[cfg(all(windows, target_arch = "aarch64"))]
        const ASSET_NAME: &str = "NickvisionParabolicSetup-arm64.exe";
        #[cfg(all(windows, not(target_arch = "aarch64")))]
        const ASSET_NAME: &str = "NickvisionParabolicSetup-x64.exe";
        let directory = dirs::cache_dir()
            .unwrap_or_default()
            .join(info::APP_REPO_OWNER)
            .join(info::APP_REPO_NAME);
        let cache = directory.join("releases.json");
        let releases: Vec<Release> = match async {
            if fs::metadata(&cache)
                .await
                .ok()?
                .modified()
                .ok()?
                .elapsed()
                .ok()?
                >= Duration::from_hours(12)
            {
                return None;
            }
            serde_json::from_slice(&fs::read(&cache).await.ok()?).ok()
        }
        .await
        {
            Some(releases) => releases,
            None => {
                let bytes = reqwest::Client::builder()
                    .user_agent(USER_AGENT)
                    .connect_timeout(Duration::from_secs(15))
                    .timeout(Duration::from_secs(30))
                    .build()?
                    .get(format!(
                        "https://api.github.com/repos/{}/{}/releases?per_page=5",
                        info::APP_REPO_OWNER,
                        info::APP_REPO_NAME
                    ))
                    .header(header::ACCEPT, "application/vnd.github+json")
                    .header("X-GitHub-Api-Version", "2026-03-10")
                    .send()
                    .await?
                    .error_for_status()?
                    .bytes()
                    .await?;
                let releases = serde_json::from_slice(&bytes)?;
                fs::create_dir_all(&directory).await?;
                fs::write(&cache, &bytes).await?;
                releases
            }
        };
        Ok(releases
            .into_iter()
            .filter(|release| {
                !release.draft && (self.options.allow_preview_updates || !release.prerelease)
            })
            .find_map(|release| {
                let asset = release
                    .assets
                    .into_iter()
                    .find(|asset| asset.name.eq_ignore_ascii_case(ASSET_NAME))?;
                Some(Info {
                    asset_digest: asset
                        .digest
                        .filter(|digest| !digest.is_empty())?
                        .to_lowercase()
                        .trim_start_matches("sha256:")
                        .to_owned(),
                    asset_name: asset.name,
                    asset_url: asset.browser_download_url,
                    changelog: release.body.unwrap_or_default(),
                    is_prerelease: release.prerelease,
                    version: Version::parse(
                        release
                            .tag_name
                            .strip_prefix(['v', 'V'])
                            .unwrap_or(&release.tag_name),
                    )
                    .ok()
                    .filter(|version| *version > *info::APP_VERSION)?,
                })
            }))
    }

    pub async fn download_update(
        &self,
        update: &Info,
        progress: impl Fn(u64, u64),
    ) -> Result<PathBuf, Error> {
        let directory = dirs::cache_dir()
            .unwrap_or_default()
            .join(info::APP_REPO_OWNER)
            .join(info::APP_REPO_NAME);
        let destination = directory.join(
            Path::new(&update.asset_name)
                .file_name()
                .unwrap_or_default(),
        );
        fs::create_dir_all(&directory).await?;
        match async {
            let mut response = reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .connect_timeout(Duration::from_secs(15))
                .build()?
                .get(&update.asset_url)
                .header(header::ACCEPT, "application/octet-stream")
                .send()
                .await?
                .error_for_status()?;
            let mut file = fs::File::create(&destination).await?;
            let mut hasher = Sha256::new();
            let mut downloaded = 0;
            while let Some(chunk) = response.chunk().await? {
                file.write_all(&chunk).await?;
                hasher.update(&chunk);
                downloaded += chunk.len() as u64;
                progress(downloaded, response.content_length().unwrap_or_default());
            }
            file.flush().await?;
            Ok(hasher
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>())
        }
        .await
        {
            Ok(digest) if digest == update.asset_digest => Ok(destination),
            result => {
                let _ = fs::remove_file(&destination).await;
                Err(result.err().unwrap_or(Error::DigestMismatch))
            }
        }
    }

    pub fn set_options(&mut self, options: Options) {
        self.options = options;
    }
}
