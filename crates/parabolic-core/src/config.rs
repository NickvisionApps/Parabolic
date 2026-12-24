use crate::{
    aria2, database, discovery, download, extractor, history, postprocessing, translation, update,
    window,
};
use rusqlite::{OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub fn aria2_options() -> Result<aria2::Options, Error> {
    get("aria2_options", aria2::Options::default)
}

pub fn discovery_options() -> Result<discovery::Options, Error> {
    get("discovery_options", discovery::Options::default)
}

pub fn download_options() -> Result<download::Options, Error> {
    get("download_options", download::Options::default)
}

pub fn extractor_options() -> Result<extractor::Options, Error> {
    get("extractor_options", extractor::Options::default)
}

pub fn history_options() -> Result<history::Options, Error> {
    get("history_options", history::Options::default)
}

pub fn postprocessing_options() -> Result<postprocessing::Options, Error> {
    get("postprocessing_options", postprocessing::Options::default)
}

pub fn previous_download_options() -> Result<download::PreviousDownloadOptions, Error> {
    get(
        "previous_download_options",
        download::PreviousDownloadOptions::default,
    )
}

pub fn set_aria2_options(value: aria2::Options) -> Result<(), Error> {
    set("aria2_options", value)
}

pub fn set_discovery_options(value: discovery::Options) -> Result<(), Error> {
    set("discovery_options", value)
}

pub fn set_download_options(value: download::Options) -> Result<(), Error> {
    set("download_options", value)
}

pub fn set_extractor_options(value: extractor::Options) -> Result<(), Error> {
    set("extractor_options", value)
}

pub fn set_history_options(value: history::Options) -> Result<(), Error> {
    set("history_options", value)
}

pub fn set_postprocessing_options(value: postprocessing::Options) -> Result<(), Error> {
    set("postprocessing_options", value)
}

pub fn set_previous_download_options(
    value: download::PreviousDownloadOptions,
) -> Result<(), Error> {
    set("previous_download_options", value)
}

pub fn set_translation_options(value: translation::Options) -> Result<(), Error> {
    set("translation_options", value)?;
    translation::use_user_language().map_err(|translation::Error::Config(error)| error)
}

pub fn set_update_options(value: update::Options) -> Result<(), Error> {
    set("update_options", value)
}

pub fn set_window_options(value: window::Options) -> Result<(), Error> {
    set("window_options", value)
}

pub fn translation_options() -> Result<translation::Options, Error> {
    get("translation_options", translation::Options::default)
}

pub fn update_options() -> Result<update::Options, Error> {
    get("update_options", update::Options::default)
}

pub fn window_options() -> Result<window::Options, Error> {
    get("window_options", window::Options::default)
}

fn get<T: DeserializeOwned>(key: &str, default: impl FnOnce() -> T) -> Result<T, Error> {
    let connection = database::connect()?;
    match connection
        .query_row(
            "SELECT value FROM config WHERE key = ?",
            params![key],
            |row| row.get(0),
        )
        .optional()?
    {
        Some(value) => Ok(serde_json::from_value(value)?),
        None => Ok(default()),
    }
}

fn set<T: Serialize>(key: &str, value: T) -> Result<(), Error> {
    database::connect()?.execute(
        "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, serde_json::to_value(value)?],
    )?;
    Ok(())
}
