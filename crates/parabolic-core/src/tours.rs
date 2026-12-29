use crate::{app, database};
use rusqlite::{OptionalExtension, params};
use semver::Version;

#[derive(Debug, thiserror::Error)]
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
    NewRustEngine = 2,
}

pub fn clear_all() -> Result<(), Error> {
    database::connect()?.execute("DELETE FROM tours", [])?;
    Ok(())
}

pub fn complete(tour: Tour) -> Result<(), Error> {
    database::connect()?.execute(
        "INSERT OR REPLACE INTO tours (key, completed, version) VALUES (?, TRUE, ?)",
        params![tour as u8, app::VERSION.to_string()],
    )?;
    Ok(())
}

pub fn is_completed(tour: Tour, require_version: bool) -> Result<bool, Error> {
    match database::connect()?
        .query_row(
            "SELECT version FROM tours WHERE key = ? AND completed",
            params![tour as u8],
            |row| row.get::<_, String>(0),
        )
        .optional()?
    {
        Some(version) => Ok(!require_version
            || !app::VERSION
                .cmp_precedence(&Version::parse(&version)?)
                .is_gt()),
        None => Ok(false),
    }
}
