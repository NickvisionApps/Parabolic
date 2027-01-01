use crate::{database, download, keyring};
use rusqlite::{OptionalExtension, params};
use std::slice;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Keyring(#[from] keyring::Error),
    #[error("the recovered download could not be found")]
    NotFound,
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug)]
pub struct Record {
    credential_required: bool,
    entry: download::Entry,
    id: u32,
}

impl Record {
    pub fn new(id: u32, entry: download::Entry) -> Self {
        Self {
            credential_required: entry.credential().is_some(),
            entry,
            id,
        }
    }

    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            credential_required: row.get(2)?,
            entry: serde_json::from_value(row.get(1)?).or_else(|error| {
                Err(rusqlite::Error::FromSqlConversionFailure(
                    1,
                    row.get_ref(1)?.data_type(),
                    Box::new(error),
                ))
            })?,
            id: row.get(0)?,
        })
    }

    pub fn credential_required(&self) -> bool {
        self.credential_required
    }

    fn set_credential_required(&mut self, value: bool) {
        self.credential_required = value;
    }

    pub fn entry(&self) -> &download::Entry {
        &self.entry
    }

    fn entry_mut(&mut self) -> &mut download::Entry {
        &mut self.entry
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}

pub fn add_or_update(record: &Record) -> Result<(), Error> {
    add_or_update_all(slice::from_ref(record))
}

pub fn add_or_update_all(records: &[Record]) -> Result<(), Error> {
    if records.is_empty() {
        return Ok(());
    }
    let mut connection = database::connect()?;
    let transaction = connection.transaction()?;
    for record in records {
        transaction.execute(
            "INSERT OR REPLACE INTO recovery (id, entry, credential_required) VALUES (?, ?, ?)",
            params![
                record.id(),
                serde_json::to_value(record.entry())?,
                record.entry().credential().is_some()
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn all() -> Result<Vec<Record>, Error> {
    let connection = database::connect()?;
    let mut statement =
        connection.prepare("SELECT id, entry, credential_required FROM recovery ORDER BY id")?;
    Ok(statement
        .query_map([], Record::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn clear() -> Result<(), Error> {
    database::connect()?.execute("DELETE FROM recovery", [])?;
    Ok(())
}

pub fn get(id: u32) -> Result<Record, Error> {
    let mut record = database::connect()?
        .query_row(
            "SELECT id, entry, credential_required FROM recovery WHERE id = ?",
            params![id],
            Record::from_row,
        )
        .optional()?
        .ok_or(Error::NotFound)?;
    if record.credential_required()
        && let Some(credential_id) = record
            .entry()
            .credential()
            .map(|credential| credential.id().to_owned())
    {
        match keyring::get(&credential_id) {
            Ok(credential) => {
                record.entry_mut().set_credential(Some(credential));
                record.set_credential_required(false);
            }
            Err(keyring::Error::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(record)
}

pub fn remove(id: u32) -> Result<(), Error> {
    if database::connect()?.execute("DELETE FROM recovery WHERE id = ?", params![id])? == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

pub fn remove_all(ids: &[u32]) -> Result<(), Error> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut connection = database::connect()?;
    let transaction = connection.transaction()?;
    for id in ids {
        transaction.execute("DELETE FROM recovery WHERE id = ?", params![id])?;
    }
    transaction.commit()?;
    Ok(())
}
