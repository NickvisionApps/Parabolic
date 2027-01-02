use crate::{app, database};
use parabolic_macros::HumanError;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, thiserror::Error, HumanError)]
#[human(prefix = "KEY")]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error("the credential name cannot be empty")]
    #[human(code = 1, description = translation::_g("Enter a name for the credential."), expected)]
    EmptyName,
    #[error("the credential password cannot be empty")]
    #[human(code = 2, description = translation::_g("Enter a password for the credential."), expected)]
    EmptyPassword,
    #[error("a credential with this name already exists")]
    #[human(code = 3, description = translation::_g("A credential with that name already exists."), expected)]
    NameTaken,
    #[error("the credential could not be found")]
    #[human(code = 4, description = translation::_g("This credential no longer exists."))]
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

    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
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

    pub const fn created_on_seconds(&self) -> i64 {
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

    pub const fn modified_on_seconds(&self) -> i64 {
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

    pub fn touch(&mut self) {
        self.modified_on = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or_default(|duration| i64::try_from(duration.as_secs()).unwrap_or_default());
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
            .map_or_default(|duration| i64::try_from(duration.as_secs()).unwrap_or_default());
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
    validate(credential)?;
    let entry = ::keyring::Entry::new(app::ID, credential.id())?;
    entry.set_password(credential.password())?;
    if let Err(error) = database::connect()
        .map_err(Error::from)
        .and_then(|connection| {
            connection.execute(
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
            Ok(())
        })
    {
        entry.delete_credential().ok();
        return Err(error);
    }
    Ok(())
}

pub fn all() -> Result<Vec<Credential>, Error> {
    let connection = database::connect()?;
    let mut statement = connection.prepare(
        "SELECT id, name, url, username, icon, note, created_on, modified_on FROM credentials ORDER BY name COLLATE NOCASE",
    )?;
    let mut credentials = statement
        .query_map([], Credential::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for credential in &mut credentials {
        match ::keyring::Entry::new(app::ID, credential.id())?.get_password() {
            Ok(password) => credential.set_password(password),
            Err(::keyring::Error::BadEncoding(_) | ::keyring::Error::NoEntry) => {}
            Err(error) => return Err(Error::Platform(error)),
        }
    }
    Ok(credentials)
}

pub fn remove(id: &str) -> Result<(), Error> {
    match ::keyring::Entry::new(app::ID, id)?.delete_credential() {
        Ok(()) | Err(::keyring::Error::NoEntry) => {}
        Err(error) => return Err(Error::Platform(error)),
    }
    if database::connect()?.execute("DELETE FROM credentials WHERE id = ?", params![id])? == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

pub fn update(credential: &mut Credential, previous: &Credential) -> Result<(), Error> {
    let changed = credential.password() != previous.password();
    if let Err(error) = validate(credential)
        && (changed || !matches!(error, Error::EmptyPassword))
    {
        return Err(error);
    }
    if changed {
        ::keyring::Entry::new(app::ID, credential.id())?.set_password(credential.password())?;
    }
    credential.touch();
    if let Err(error) = database::connect()
        .map_err(Error::from)
        .and_then(|connection| {
            if connection.execute(
                "UPDATE credentials SET name = ?, url = ?, username = ?, icon = ?, note = ?, modified_on = ? WHERE id = ?",
                params![
                    credential.name(),
                    credential.url(),
                    credential.username(),
                    credential.icon(),
                    credential.note(),
                    credential.modified_on_seconds(),
                    credential.id()
                ],
            )? == 0
            {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    {
        if changed && let Ok(entry) = ::keyring::Entry::new(app::ID, credential.id()) {
            if previous.password().is_empty() {
                entry.delete_credential().ok();
            } else {
                entry.set_password(previous.password()).ok();
            }
        }
        return Err(error);
    }
    Ok(())
}

pub fn validate(credential: &Credential) -> Result<(), Error> {
    if credential.name().trim().is_empty() {
        return Err(Error::EmptyName);
    }
    if database::connect()?
        .prepare(
            "SELECT id, name, url, username, icon, note, created_on, modified_on FROM credentials ORDER BY name COLLATE NOCASE",
        )?
        .query_map([], Credential::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .iter()
        .any(|other| {
            other.id() != credential.id()
                && other.name().trim().to_lowercase() == credential.name().trim().to_lowercase()
        })
    {
        return Err(Error::NameTaken);
    }
    if credential.password().trim().is_empty() {
        return Err(Error::EmptyPassword);
    }
    Ok(())
}
