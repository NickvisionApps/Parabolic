use crate::{
    aria2, database, discovery, download, history, network, postprocessing, translation, update,
    window,
};
use rusqlite::{OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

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
    get("aria2_options")
}

pub fn discovery_options() -> Result<discovery::Options, Error> {
    get("discovery_options")
}

pub fn download_options() -> Result<download::Options, Error> {
    get("download_options")
}

pub fn get_all_raw() -> Result<Vec<(String, Value)>, Error> {
    let connection = database::connect()?;
    let mut statement = connection.prepare("SELECT key, value FROM config ORDER BY key")?;
    Ok(statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?)
}

pub fn history_options() -> Result<history::Options, Error> {
    get("history_options")
}

pub fn network_options() -> Result<network::Options, Error> {
    get("network_options")
}

pub fn postprocessing_options() -> Result<postprocessing::Options, Error> {
    get("postprocessing_options")
}

pub fn previous_download_options() -> Result<download::PreviousDownloadOptions, Error> {
    get("previous_download_options")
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

pub fn set_history_options(value: history::Options) -> Result<(), Error> {
    set("history_options", value)
}

pub fn set_network_options(value: network::Options) -> Result<(), Error> {
    set("network_options", value)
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
    get("translation_options")
}

pub fn update_options() -> Result<update::Options, Error> {
    get("update_options")
}

pub fn window_options() -> Result<window::Options, Error> {
    get("window_options")
}

fn get<T: Default + DeserializeOwned>(key: &str) -> Result<T, Error> {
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
        None => Ok(T::default()),
    }
}

fn set<T: Serialize>(key: &str, value: T) -> Result<(), Error> {
    database::connect()?.execute(
        "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, serde_json::to_value(value)?],
    )?;
    Ok(())
}
