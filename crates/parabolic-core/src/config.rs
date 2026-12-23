use crate::{
    aria2, database, discovery, download, extractor, history, postprocessing, translation, update,
    window,
};
use serde::{Serialize, de::DeserializeOwned};
use sqlx::types::Json;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(database::Error::Sqlx(error))
    }
}

pub async fn aria2_options() -> Result<aria2::Options, Error> {
    get("aria2_options", aria2::Options::default).await
}

pub async fn discovery_options() -> Result<discovery::Options, Error> {
    get("discovery_options", discovery::Options::default).await
}

pub async fn download_options() -> Result<download::Options, Error> {
    get("download_options", download::Options::default).await
}

pub async fn extractor_options() -> Result<extractor::Options, Error> {
    get("extractor_options", extractor::Options::default).await
}

pub async fn history_options() -> Result<history::Options, Error> {
    get("history_options", history::Options::default).await
}

pub async fn postprocessing_options() -> Result<postprocessing::Options, Error> {
    get("postprocessing_options", postprocessing::Options::default).await
}

pub async fn previous_download_options() -> Result<download::PreviousDownloadOptions, Error> {
    get(
        "previous_download_options",
        download::PreviousDownloadOptions::default,
    )
    .await
}

pub async fn set_aria2_options(value: aria2::Options) -> Result<(), Error> {
    set("aria2_options", value).await
}

pub async fn set_discovery_options(value: discovery::Options) -> Result<(), Error> {
    set("discovery_options", value).await
}

pub async fn set_download_options(value: download::Options) -> Result<(), Error> {
    set("download_options", value).await
}

pub async fn set_extractor_options(value: extractor::Options) -> Result<(), Error> {
    set("extractor_options", value).await
}

pub async fn set_history_options(value: history::Options) -> Result<(), Error> {
    set("history_options", value).await
}

pub async fn set_postprocessing_options(value: postprocessing::Options) -> Result<(), Error> {
    set("postprocessing_options", value).await
}

pub async fn set_previous_download_options(
    value: download::PreviousDownloadOptions,
) -> Result<(), Error> {
    set("previous_download_options", value).await
}

pub async fn set_translation_options(value: translation::Options) -> Result<(), Error> {
    set("translation_options", value).await
}

pub async fn set_update_options(value: update::Options) -> Result<(), Error> {
    set("update_options", value).await
}

pub async fn set_window_options(value: window::Options) -> Result<(), Error> {
    set("window_options", value).await
}

pub async fn translation_options() -> Result<translation::Options, Error> {
    get("translation_options", translation::Options::default).await
}

pub async fn update_options() -> Result<update::Options, Error> {
    get("update_options", update::Options::default).await
}

pub async fn window_options() -> Result<window::Options, Error> {
    get("window_options", window::Options::default).await
}

async fn get<T: DeserializeOwned + Send + Unpin + 'static>(
    key: &str,
    default: impl FnOnce() -> T,
) -> Result<T, Error> {
    Ok(sqlx::query_scalar("SELECT value FROM config WHERE key = ?")
        .bind(key)
        .fetch_optional(&database::connect().await?)
        .await?
        .map_or_else(default, |Json(value)| value))
}

async fn set<T: Serialize>(key: &str, value: T) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(Json(value))
    .execute(&database::connect().await?)
    .await?;
    Ok(())
}
