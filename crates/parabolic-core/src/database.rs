use crate::app;
use parabolic_macros::HumanError;
use rusqlite::{Connection, TransactionBehavior};
use std::{fs, io, path::PathBuf};

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "DB")]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the database migration version is invalid")]
    #[human(code = 1, description = translation::_g("The app's database version is incompatible with this release."))]
    MigrationVersion,
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub fn connect() -> Result<Connection, Error> {
    const MIGRATIONS: [&str; 5] = [
        include_str!("../migrations/0001_create_config.sql"),
        include_str!("../migrations/0002_create_credentials.sql"),
        include_str!("../migrations/0003_create_history.sql"),
        include_str!("../migrations/0004_create_recovery.sql"),
        include_str!("../migrations/0005_create_tours.sql"),
    ];
    let path = path();
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let mut connection = Connection::open(path)?;
    let current: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if usize::try_from(current) != Ok(MIGRATIONS.len()) {
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: u32 =
            transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let applied = usize::try_from(version).unwrap_or(usize::MAX);
        if applied > MIGRATIONS.len() {
            return Err(Error::MigrationVersion);
        }
        for (next, migration) in (1_u32..).zip(MIGRATIONS).skip(applied) {
            transaction.execute_batch(migration)?;
            transaction.pragma_update(None, "user_version", next)?;
        }
        transaction.commit()?;
    }
    Ok(connection)
}

pub fn path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_default()
        .join(app::NAME)
        .join("parabolic.db")
}
