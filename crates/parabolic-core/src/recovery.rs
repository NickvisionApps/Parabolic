use crate::{database, download, keyring};
use sqlx::types::Json;
use std::slice;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Keyring(#[from] keyring::Error),
    #[error("the recovered download could not be found")]
    NotFound,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Record {
    credential_required: bool,
    #[sqlx(json)]
    entry: download::Entry,
    id: u32,
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(database::Error::Sqlx(error))
    }
}

impl Record {
    pub fn new(id: u32, entry: download::Entry) -> Self {
        Self {
            credential_required: entry.credential().is_some(),
            entry,
            id,
        }
    }

    pub fn credential_required(&self) -> bool {
        self.credential_required
    }

    pub fn entry(&self) -> &download::Entry {
        &self.entry
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}

pub async fn add_or_update(record: &Record) -> Result<(), Error> {
    add_or_update_all(slice::from_ref(record)).await
}

pub async fn add_or_update_all(records: &[Record]) -> Result<(), Error> {
    if records.is_empty() {
        return Ok(());
    }
    let mut transaction = database::connect().await?.begin().await?;
    for record in records {
        sqlx::query(
            "INSERT OR REPLACE INTO recovery (id, entry, credential_required) VALUES (?, ?, ?)",
        )
        .bind(record.id)
        .bind(Json(&record.entry))
        .bind(record.credential_required)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}

pub async fn clear() -> Result<(), Error> {
    sqlx::query("DELETE FROM recovery")
        .execute(&database::connect().await?)
        .await?;
    Ok(())
}

pub async fn get(id: u32) -> Result<Record, Error> {
    let mut record: Record =
        sqlx::query_as("SELECT id, entry, credential_required FROM recovery WHERE id = ?")
            .bind(id)
            .fetch_optional(&database::connect().await?)
            .await?
            .ok_or(Error::NotFound)?;
    if record.credential_required
        && let Some(name) = record
            .entry
            .credential()
            .map(|credential| credential.name().to_owned())
    {
        match keyring::get(&name).await {
            Ok(credential) => {
                record.entry.set_credential(Some(credential));
                record.credential_required = false;
            }
            Err(keyring::Error::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(record)
}

pub async fn get_all() -> Result<Vec<Record>, Error> {
    Ok(
        sqlx::query_as("SELECT id, entry, credential_required FROM recovery ORDER BY id")
            .fetch_all(&database::connect().await?)
            .await?,
    )
}

pub async fn remove(id: u32) -> Result<(), Error> {
    if sqlx::query("DELETE FROM recovery WHERE id = ?")
        .bind(id)
        .execute(&database::connect().await?)
        .await?
        .rows_affected()
        == 0
    {
        return Err(Error::NotFound);
    }
    Ok(())
}

pub async fn remove_all(ids: &[u32]) -> Result<(), Error> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut transaction = database::connect().await?.begin().await?;
    for id in ids {
        sqlx::query("DELETE FROM recovery WHERE id = ?")
            .bind(id)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(())
}
