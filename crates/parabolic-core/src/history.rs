use crate::database;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use sqlx::SqlitePool;
use std::{
    path::{Path, PathBuf},
    slice,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error("the history record could not be found")]
    NotFound,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i16)]
pub enum Length {
    Never = 0,
    OneDay = 1,
    #[default]
    OneWeek = 7,
    OneMonth = 30,
    ThreeMonths = 90,
    SixMonths = 180,
    OneYear = 365,
    Forever = -1,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(rename = "historyLength", alias = "HistoryLength")]
    length: Length,
    #[serde(rename = "historySortNewestFirst", alias = "HistorySortNewestFirst")]
    sort_newest: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Record {
    downloaded_on: i64,
    #[sqlx(try_from = "String")]
    path: PathBuf,
    title: String,
    url: String,
}

#[derive(Debug, Clone)]
pub struct Store {
    options: Options,
    pool: SqlitePool,
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(database::Error::Sqlx(error))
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

    pub fn downloaded_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.downloaded_on).unwrap_or_default())
    }

    pub fn set_downloaded_on(&mut self, value: SystemTime) {
        self.downloaded_on = value
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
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

impl Store {
    pub async fn new(options: Options) -> Result<Self, Error> {
        Ok(Self {
            options,
            pool: database::connect().await?,
        })
    }

    pub async fn add_or_update(&self, record: &Record) -> Result<(), Error> {
        self.add_or_update_all(slice::from_ref(record)).await
    }

    pub async fn add_or_update_all(&self, records: &[Record]) -> Result<(), Error> {
        self.prune_expired().await?;
        if self.options.length == Length::Never || records.is_empty() {
            return Ok(());
        }
        let mut transaction = self.pool.begin().await?;
        for record in records {
            sqlx::query(
                "INSERT OR REPLACE INTO history (url, title, path, downloaded_on) VALUES (?, ?, ?, ?)",
            )
            .bind(&record.url)
            .bind(&record.title)
            .bind(record.path.to_string_lossy().into_owned())
            .bind(record.downloaded_on)
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(())
    }

    pub async fn clear(&self) -> Result<(), Error> {
        self.prune_expired().await?;
        sqlx::query("DELETE FROM history")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get(&self, url: &str) -> Result<Record, Error> {
        self.prune_expired().await?;
        sqlx::query_as("SELECT url, title, path, downloaded_on FROM history WHERE url = ?")
            .bind(url)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(Error::NotFound)
    }

    pub async fn get_all(&self) -> Result<Vec<Record>, Error> {
        self.prune_expired().await?;
        Ok(sqlx::query_as(if self.options.sort_newest {
            "SELECT url, title, path, downloaded_on FROM history ORDER BY downloaded_on DESC"
        } else {
            "SELECT url, title, path, downloaded_on FROM history ORDER BY downloaded_on ASC"
        })
        .fetch_all(&self.pool)
        .await?)
    }

    async fn prune_expired(&self) -> Result<(), Error> {
        if self.options.length != Length::Forever {
            sqlx::query("DELETE FROM history WHERE downloaded_on <= unixepoch() - ?")
                .bind((self.options.length as i64 + 1) * 86400)
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    pub async fn remove(&self, url: &str) -> Result<(), Error> {
        self.prune_expired().await?;
        if sqlx::query("DELETE FROM history WHERE url = ?")
            .bind(url)
            .execute(&self.pool)
            .await?
            .rows_affected()
            == 0
        {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub fn set_options(&mut self, options: Options) {
        self.options = options;
    }
}
