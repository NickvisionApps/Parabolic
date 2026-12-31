use crate::{app, database};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error("the credential name cannot be empty")]
    EmptyName,
    #[error("the credential password cannot be empty")]
    EmptyPassword,
    #[error("a credential with this name already exists")]
    NameTaken,
    #[error("the credential could not be found")]
    NotFound,
    #[error(transparent)]
    Platform(#[from] ::keyring::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Credential {
    created_on: i64,
    icon: String,
    id: String,
    modified_on: i64,
    name: String,
    note: String,
    #[serde(skip_serializing)]
    password: String,
    url: String,
    username: String,
}

impl Credential {
    pub fn new(
        name: impl Into<String>,
        url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            password: password.into(),
            url: url.into(),
            username: username.into(),
            ..Self::default()
        }
    }

    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            created_on: row.get(6)?,
            icon: row.get(4)?,
            id: row.get(0)?,
            modified_on: row.get(7)?,
            name: row.get(1)?,
            note: row.get(5)?,
            password: String::new(),
            url: row.get(2)?,
            username: row.get(3)?,
        })
    }

    pub fn contains(&self, search: &str) -> bool {
        let search = search.to_lowercase();
        self.name.to_lowercase().contains(&search)
            || self.note.to_lowercase().contains(&search)
            || self.url.to_lowercase().contains(&search)
            || self.username.to_lowercase().contains(&search)
    }

    pub fn created_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.created_on).unwrap_or_default())
    }

    fn created_on_seconds(&self) -> i64 {
        self.created_on
    }

    pub fn icon(&self) -> &str {
        &self.icon
    }

    pub fn set_icon(&mut self, value: impl Into<String>) {
        self.icon = value.into();
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn modified_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.modified_on).unwrap_or_default())
    }

    fn modified_on_seconds(&self) -> i64 {
        self.modified_on
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    pub fn note(&self) -> &str {
        &self.note
    }

    pub fn set_note(&mut self, value: impl Into<String>) {
        self.note = value.into();
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    pub fn set_password(&mut self, value: impl Into<String>) {
        self.password = value.into();
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn set_url(&mut self, value: impl Into<String>) {
        self.url = value.into();
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn set_username(&mut self, value: impl Into<String>) {
        self.username = value.into();
    }
}

impl Default for Credential {
    fn default() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
        Self {
            created_on: now,
            icon: String::new(),
            id: Uuid::new_v4().to_string(),
            modified_on: now,
            name: String::new(),
            note: String::new(),
            password: String::new(),
            url: String::new(),
            username: String::new(),
        }
    }
}

impl Eq for Credential {}

impl PartialEq for Credential {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

pub fn add(credential: &Credential) -> Result<(), Error> {
    if credential.name().is_empty() {
        return Err(Error::EmptyName);
    }
    if credential.password().is_empty() {
        return Err(Error::EmptyPassword);
    }
    let mut connection = database::connect()?;
    let transaction = connection.transaction()?;
    if transaction
        .query_row(
            "SELECT 1 FROM credentials WHERE name = ? COLLATE NOCASE",
            params![credential.name()],
            |_| Ok(()),
        )
        .optional()?
        .is_some()
    {
        return Err(Error::NameTaken);
    }
    transaction.execute(
        "INSERT INTO credentials (id, name, url, username, icon, note, created_on, modified_on) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            credential.id(),
            credential.name(),
            credential.url(),
            credential.username(),
            credential.icon(),
            credential.note(),
            credential.created_on_seconds(),
            credential.modified_on_seconds()
        ],
    )?;
    ::keyring::Entry::new(app::ID, credential.id())?.set_password(credential.password())?;
    transaction.commit()?;
    Ok(())
}

pub fn all() -> Result<Vec<Credential>, Error> {
    let connection = database::connect()?;
    let mut statement = connection.prepare(
        "SELECT id, name, url, username, icon, note, created_on, modified_on FROM credentials ORDER BY name COLLATE NOCASE",
    )?;
    Ok(statement
        .query_map([], Credential::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn clear() -> Result<(), Error> {
    for credential in all()? {
        match ::keyring::Entry::new(app::ID, credential.id())
            .and_then(|entry| entry.delete_credential())
        {
            Ok(()) | Err(::keyring::Error::NoEntry) => {}
            Err(e) => return Err(Error::Platform(e)),
        }
    }
    database::connect()?.execute("DELETE FROM credentials", [])?;
    Ok(())
}

pub fn get(id: &str) -> Result<Credential, Error> {
    let mut credential = database::connect()?
        .query_row(
            "SELECT id, name, url, username, icon, note, created_on, modified_on FROM credentials WHERE id = ?",
            params![id],
            Credential::from_row,
        )
        .optional()?
        .ok_or(Error::NotFound)?;
    credential.set_password(match ::keyring::Entry::new(app::ID, id)?.get_password() {
        Ok(password) => password,
        Err(::keyring::Error::NoEntry) => return Err(Error::NotFound),
        Err(e) => return Err(Error::Platform(e)),
    });
    Ok(credential)
}

pub fn remove(id: &str) -> Result<(), Error> {
    if database::connect()?.execute("DELETE FROM credentials WHERE id = ?", params![id])? == 0 {
        return Err(Error::NotFound);
    }
    match ::keyring::Entry::new(app::ID, id).and_then(|entry| entry.delete_credential()) {
        Ok(()) | Err(::keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Error::Platform(e)),
    }
}

pub fn update(credential: &Credential) -> Result<(), Error> {
    if credential.name().is_empty() {
        return Err(Error::EmptyName);
    }
    let mut connection = database::connect()?;
    let transaction = connection.transaction()?;
    if transaction
        .query_row(
            "SELECT 1 FROM credentials WHERE name = ? COLLATE NOCASE AND id <> ?",
            params![credential.name(), credential.id()],
            |_| Ok(()),
        )
        .optional()?
        .is_some()
    {
        return Err(Error::NameTaken);
    }
    if transaction.execute(
        "UPDATE credentials SET name = ?, url = ?, username = ?, icon = ?, note = ?, modified_on = unixepoch() WHERE id = ?",
        params![
            credential.name(),
            credential.url(),
            credential.username(),
            credential.icon(),
            credential.note(),
            credential.id()
        ],
    )? == 0
    {
        return Err(Error::NotFound);
    }
    if !credential.password().is_empty() {
        ::keyring::Entry::new(app::ID, credential.id())?.set_password(credential.password())?;
    }
    transaction.commit()?;
    Ok(())
}
