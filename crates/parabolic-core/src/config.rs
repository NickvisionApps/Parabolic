use crate::database;
use parabolic_macros::HumanError;
use rusqlite::{OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, thiserror::Error, HumanError)]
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
        Ok(())
    }
}
