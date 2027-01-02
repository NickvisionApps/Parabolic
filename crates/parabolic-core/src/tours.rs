use crate::{app, database};
use parabolic_macros::HumanError;
use rusqlite::{OptionalExtension, params};
use semver::Version;

#[derive(Debug, thiserror::Error, HumanError)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Semver(#[from] semver::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Tour {
    LegalDisclaimer = 0,
    Changelog = 1,
}

impl Tour {
    pub fn complete(self) -> Result<(), Error> {
        database::connect()?.execute(
            "INSERT OR REPLACE INTO tours (key, completed, version) VALUES (?, TRUE, ?)",
            params![self as u8, app::VERSION.to_string()],
        )?;
        Ok(())
    }

    pub fn is_completed(self) -> Result<bool, Error> {
        Ok(self.completed_version()?.is_some())
    }

    pub fn is_completed_for_version(self) -> Result<bool, Error> {
        match self.completed_version()? {
            Some(version) => Ok(!app::VERSION
                .cmp_precedence(&Version::parse(&version)?)
                .is_gt()),
            None => Ok(false),
        }
    }

    fn completed_version(self) -> Result<Option<String>, Error> {
        Ok(database::connect()?
            .query_row(
                "SELECT version FROM tours WHERE key = ? AND completed",
                params![self as u8],
                |row| row.get(0),
            )
            .optional()?)
    }
}

pub fn clear_all() -> Result<(), Error> {
    database::connect()?.execute("DELETE FROM tours", [])?;
    Ok(())
}
