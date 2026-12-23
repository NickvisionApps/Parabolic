use crate::{database, info};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("a credential with this name already exists")]
    AlreadyExists,
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error("the credential name cannot be empty")]
    EmptyName,
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
    #[error("the credential could not be found")]
    NotFound,
    #[error(transparent)]
    Platform(#[from] ::keyring::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(default)]
pub struct Credential {
    created_on: i64,
    icon: String,
    modified_on: i64,
    #[serde(alias = "Name")]
    name: String,
    note: String,
    #[serde(alias = "Password")]
    #[sqlx(skip)]
    password: String,
    #[serde(alias = "Url")]
    url: String,
    #[serde(alias = "Username")]
    username: String,
}

#[derive(Debug, Clone)]
pub struct Store {
    pool: SqlitePool,
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(database::Error::Sqlx(error))
    }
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

    pub fn created_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.created_on).unwrap_or_default())
    }

    pub fn icon(&self) -> &str {
        &self.icon
    }

    pub fn set_icon(&mut self, value: impl Into<String>) {
        self.icon = value.into();
    }

    pub fn modified_on(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(self.modified_on).unwrap_or_default())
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
        self.name == other.name
    }
}

impl Store {
    pub async fn new() -> Result<Self, Error> {
        Ok(Self {
            pool: database::connect().await?,
        })
    }

    pub async fn add(&self, credential: &Credential) -> Result<(), Error> {
        if credential.name.is_empty() {
            return Err(Error::EmptyName);
        }
        sqlx::query(
            "INSERT INTO credentials (name, url, username, icon, note, created_on, modified_on) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&credential.name)
        .bind(&credential.url)
        .bind(&credential.username)
        .bind(&credential.icon)
        .bind(&credential.note)
        .bind(credential.created_on)
        .bind(credential.modified_on)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if e.as_database_error()
                .is_some_and(|error| error.is_unique_violation())
            {
                Error::AlreadyExists
            } else {
                Error::from(e)
            }
        })?;
        if !credential.password.is_empty()
            && let Err(error) = async {
                tokio::task::spawn_blocking({
                    let credential = credential.clone();
                    move || {
                        ::keyring::Entry::new(info::APP_ID, &credential.name)
                            .and_then(|entry| entry.set_password(&credential.password))
                    }
                })
                .await??;
                Ok(())
            }
            .await
        {
            sqlx::query("DELETE FROM credentials WHERE name = ?")
                .bind(&credential.name)
                .execute(&self.pool)
                .await?;
            return Err(error);
        }
        Ok(())
    }

    pub async fn get(&self, name: &str) -> Result<Credential, Error> {
        if name.is_empty() {
            return Err(Error::EmptyName);
        }
        let mut credential: Credential = sqlx::query_as(
            "SELECT name, url, username, icon, note, created_on, modified_on FROM credentials WHERE name = ?",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::NotFound)?;
        let name = name.to_owned();
        credential.password = match tokio::task::spawn_blocking(move || {
            ::keyring::Entry::new(info::APP_ID, &name).and_then(|entry| entry.get_password())
        })
        .await?
        {
            Ok(password) => password,
            Err(::keyring::Error::NoEntry) => String::new(),
            Err(e) => return Err(Error::Platform(e)),
        };
        Ok(credential)
    }

    pub async fn get_all(&self) -> Result<Vec<Credential>, Error> {
        Ok(sqlx::query_as(
            "SELECT name, url, username, icon, note, created_on, modified_on FROM credentials ORDER BY name COLLATE NOCASE",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn remove(&self, name: &str) -> Result<(), Error> {
        if name.is_empty() {
            return Err(Error::EmptyName);
        }
        if sqlx::query("DELETE FROM credentials WHERE name = ?")
            .bind(name)
            .execute(&self.pool)
            .await?
            .rows_affected()
            == 0
        {
            return Err(Error::NotFound);
        }
        let name = name.to_owned();
        match tokio::task::spawn_blocking(move || {
            ::keyring::Entry::new(info::APP_ID, &name).and_then(|entry| entry.delete_credential())
        })
        .await?
        {
            Ok(()) | Err(::keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::Platform(e)),
        }
    }

    pub async fn update(&self, credential: &Credential) -> Result<(), Error> {
        if credential.name.is_empty() {
            return Err(Error::EmptyName);
        }
        sqlx::query("SELECT 1 FROM credentials WHERE name = ?")
            .bind(&credential.name)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(Error::NotFound)?;
        match tokio::task::spawn_blocking({
            let credential = credential.clone();
            move || {
                ::keyring::Entry::new(info::APP_ID, &credential.name).and_then(|entry| {
                    if credential.password.is_empty() {
                        entry.delete_credential()
                    } else {
                        entry.set_password(&credential.password)
                    }
                })
            }
        })
        .await?
        {
            Ok(()) | Err(::keyring::Error::NoEntry) => {}
            Err(e) => return Err(Error::Platform(e)),
        }
        if sqlx::query(
            "UPDATE credentials SET url = ?, username = ?, icon = ?, note = ?, modified_on = unixepoch() WHERE name = ?",
        )
        .bind(&credential.url)
        .bind(&credential.username)
        .bind(&credential.icon)
        .bind(&credential.note)
        .bind(&credential.name)
        .execute(&self.pool)
        .await?
        .rows_affected()
            == 0
        {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}
