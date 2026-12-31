use crate::database;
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

pub trait Configure: Default + DeserializeOwned + Serialize {
    const KEY: &str;

    fn configure(change: impl FnOnce(&mut Self)) -> Result<(), Error> {
        Self::try_configure(|options| {
            change(options);
            Ok(())
        })
    }

    fn load() -> Result<Self, Error> {
        match database::connect()?
            .query_row(
                "SELECT value FROM config WHERE key = ?",
                params![Self::KEY],
                |row| row.get(0),
            )
            .optional()?
        {
            Some(value) => Ok(serde_json::from_value(value)?),
            None => Ok(Self::default()),
        }
    }

    fn saved() -> Result<(), Error> {
        Ok(())
    }

    fn try_configure<E: From<Error>>(
        change: impl FnOnce(&mut Self) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut options = Self::load()?;
        change(&mut options)?;
        database::connect()
            .map_err(Error::from)?
            .execute(
                "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![Self::KEY, serde_json::to_value(options).map_err(Error::from)?],
            )
            .map_err(Error::from)?;
        Ok(Self::saved()?)
    }
}

pub fn all_rows() -> Result<Vec<(String, Value)>, Error> {
    let connection = database::connect()?;
    let mut statement = connection.prepare("SELECT key, value FROM config ORDER BY key")?;
    Ok(statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?)
}
