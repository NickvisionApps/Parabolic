use crate::app;
use rusqlite::{Connection, TransactionBehavior};
use std::{fs, io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the database migration version is invalid")]
    MigrationVersion,
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub fn connect() -> Result<Connection, Error> {
    let path = path();
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let mut connection = Connection::open(path)?;
    migrate(&mut connection)?;
    Ok(connection)
}

pub fn path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_default()
        .join(app::NAME)
        .join("parabolic.db")
}

fn migrate(connection: &mut Connection) -> Result<(), Error> {
    const MIGRATIONS: [&str; 5] = [
        include_str!("../migrations/0001_create_config.sql"),
        include_str!("../migrations/0002_create_credentials.sql"),
        include_str!("../migrations/0003_create_history.sql"),
        include_str!("../migrations/0004_create_recovery.sql"),
        include_str!("../migrations/0005_create_tours.sql"),
    ];
    if connection.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))?
        == MIGRATIONS.len() as u32
    {
        return Ok(());
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: u32 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > MIGRATIONS.len() as u32 {
        return Err(Error::MigrationVersion);
    }
    for (index, migration) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        transaction.execute_batch(migration)?;
        transaction.pragma_update(
            None,
            "user_version",
            u32::try_from(index).map_err(|_| Error::MigrationVersion)? + 1,
        )?;
    }
    transaction.commit()?;
    Ok(())
}
