use crate::{
    config::{self, Configure},
    database, translation,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{
    fmt,
    path::{Path, PathBuf},
    slice,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use strum::VariantArray;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error("the history record could not be found")]
    NotFound,
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, VariantArray)]
#[repr(i16)]
pub enum Length {
    Never = 0,
    OneDay = 1,
    OneWeek = 7,
    OneMonth = 30,
    ThreeMonths = 90,
    SixMonths = 180,
    OneYear = 365,
    Forever = -1,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    length: Length,
    sort_newest: bool,
}

#[derive(Debug)]
pub struct Record {
    downloaded_on: i64,
    path: PathBuf,
    title: String,
    url: String,
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Length::Never => f.write_str(&translation::_g("Never")),
            Length::OneDay => f.write_str(&translation::_g("1 Day")),
            Length::OneWeek => f.write_str(&translation::_g("1 Week")),
            Length::OneMonth => f.write_str(&translation::_g("1 Month")),
            Length::ThreeMonths => f.write_str(&translation::_g("3 Months")),
            Length::SixMonths => f.write_str(&translation::_g("6 Months")),
            Length::OneYear => f.write_str(&translation::_g("1 Year")),
            Length::Forever => f.write_str(&translation::_g("Forever")),
        }
    }
}

impl Options {
    pub fn length(&self) -> Length {
        self.length
    }

    pub fn set_length(&mut self, value: Length) {
        self.length = value;
    }

    pub fn sort_newest(&self) -> bool {
        self.sort_newest
    }

    pub fn set_sort_newest(&mut self, value: bool) {
        self.sort_newest = value;
    }
}

impl Configure for Options {
    const KEY: &str = "history_options";
}

impl Default for Options {
    fn default() -> Self {
        Self {
            length: Length::OneWeek,
            sort_newest: true,
        }
    }
}

impl Record {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            downloaded_on: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or_default(),
            path: PathBuf::new(),
            title: String::new(),
            url: url.into(),
        }
    }

    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            downloaded_on: row.get(3)?,
            path: PathBuf::from(row.get::<_, String>(2)?),
            title: row.get(1)?,
            url: row.get(0)?,
        })
    }

    pub fn downloaded_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.downloaded_on).unwrap_or_default())
    }

    pub fn set_downloaded_on(&mut self, value: SystemTime) {
        self.downloaded_on = value
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
    }

    fn downloaded_on_seconds(&self) -> i64 {
        self.downloaded_on
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn set_path(&mut self, value: impl Into<PathBuf>) {
        self.path = value.into();
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, value: impl Into<String>) {
        self.title = value.into();
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Eq for Record {}

impl PartialEq for Record {
    fn eq(&self, other: &Self) -> bool {
        self.url == other.url
    }
}

pub fn add_or_update(record: &Record) -> Result<(), Error> {
    add_or_update_all(slice::from_ref(record))
}

pub fn add_or_update_all(records: &[Record]) -> Result<(), Error> {
    prune_expired()?;
    if records.is_empty() || Options::load()?.length() == Length::Never {
        return Ok(());
    }
    let mut connection = database::connect()?;
    let transaction = connection.transaction()?;
    for record in records {
        transaction.execute(
            "INSERT OR REPLACE INTO history (url, title, path, downloaded_on) VALUES (?, ?, ?, ?)",
            params![
                record.url(),
                record.title(),
                record.path().to_string_lossy().into_owned(),
                record.downloaded_on_seconds()
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn all() -> Result<Vec<Record>, Error> {
    prune_expired()?;
    let connection = database::connect()?;
    let mut statement = connection.prepare(if Options::load()?.sort_newest() {
        "SELECT url, title, path, downloaded_on FROM history ORDER BY downloaded_on DESC"
    } else {
        "SELECT url, title, path, downloaded_on FROM history ORDER BY downloaded_on ASC"
    })?;
    Ok(statement
        .query_map([], Record::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn clear() -> Result<(), Error> {
    prune_expired()?;
    database::connect()?.execute("DELETE FROM history", [])?;
    Ok(())
}

pub fn get(url: &str) -> Result<Record, Error> {
    prune_expired()?;
    database::connect()?
        .query_row(
            "SELECT url, title, path, downloaded_on FROM history WHERE url = ?",
            params![url],
            Record::from_row,
        )
        .optional()?
        .ok_or(Error::NotFound)
}

pub fn remove(url: &str) -> Result<(), Error> {
    prune_expired()?;
    if database::connect()?.execute("DELETE FROM history WHERE url = ?", params![url])? == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

fn prune_expired() -> Result<(), Error> {
    let length = Options::load()?.length();
    if length != Length::Forever {
        database::connect()?.execute(
            "DELETE FROM history WHERE downloaded_on <= unixepoch() - ?",
            params![length as i64 * 86400],
        )?;
    }
    Ok(())
}
