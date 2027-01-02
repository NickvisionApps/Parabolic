use crate::{database, download, keyring};
use parabolic_macros::HumanError;
use rusqlite::params;
use std::slice;

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "REC")]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Keyring(#[from] keyring::Error),
    #[error("the recovered download could not be found")]
    #[human(code = 1, description = translation::_g("This download to recover could not be found."))]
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
    pub const fn new(id: u32, entry: download::Entry) -> Self {
        Self {
            credential_required: entry.credential().is_some(),
            entry,
            id,
        }
    }

    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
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

    pub const fn credential_required(&self) -> bool {
        self.credential_required
    }

    pub const fn set_credential_required(&mut self, value: bool) {
        self.credential_required = value;
    }

    pub const fn entry(&self) -> &download::Entry {
        &self.entry
    }

    pub const fn entry_mut(&mut self) -> &mut download::Entry {
        &mut self.entry
    }

    pub const fn id(&self) -> u32 {
        self.id
    }
}

pub fn all() -> Result<Vec<Record>, Error> {
    let connection = database::connect()?;
    let mut statement =
        connection.prepare("SELECT id, entry, credential_required FROM recovery ORDER BY id")?;
    let mut records = statement
        .query_map([], Record::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut credentials = None;
    for record in &mut records {
        if record.credential_required()
            && let Some(credential_id) = record
                .entry()
                .credential()
                .map(|credential| credential.id().to_owned())
        {
            if credentials.is_none() {
                credentials = Some(keyring::all()?);
            }
            if let Some(credential) = credentials.iter().flatten().find(|credential| {
                credential.id() == credential_id && !credential.password().is_empty()
            }) {
                record.entry_mut().set_credential(Some(credential.clone()));
                record.set_credential_required(false);
            }
        }
    }
    Ok(records)
}

pub fn clear() -> Result<(), Error> {
    database::connect()?.execute("DELETE FROM recovery", [])?;
    Ok(())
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

pub fn save(record: &Record) -> Result<(), Error> {
    save_all(slice::from_ref(record))
}

pub fn save_all(records: &[Record]) -> Result<(), Error> {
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
                record.credential_required() || record.entry().credential().is_some()
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}
