use crate::{database, download, keyring};
use sqlx::{SqlitePool, types::Json};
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
pub struct Item {
    credential_required: bool,
    #[sqlx(json)]
    entry: download::Entry,
    id: u32,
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

impl Item {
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

impl Store {
    pub async fn new() -> Result<Self, Error> {
        Ok(Self {
            pool: database::connect().await?,
        })
    }

    pub async fn add_or_update(&self, item: &Item) -> Result<(), Error> {
        self.add_or_update_all(slice::from_ref(item)).await
    }

    pub async fn add_or_update_all(&self, items: &[Item]) -> Result<(), Error> {
        if items.is_empty() {
            return Ok(());
        }
        let mut transaction = self.pool.begin().await?;
        for item in items {
            sqlx::query(
                "INSERT OR REPLACE INTO recovery (id, entry, credential_required) VALUES (?, ?, ?)",
            )
            .bind(item.id)
            .bind(Json(&item.entry))
            .bind(item.credential_required)
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(())
    }

    pub async fn clear(&self) -> Result<(), Error> {
        sqlx::query("DELETE FROM recovery")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get(&self, id: u32) -> Result<Item, Error> {
        let mut item: Item =
            sqlx::query_as("SELECT id, entry, credential_required FROM recovery WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?
                .ok_or(Error::NotFound)?;
        if item.credential_required
            && let Some(name) = item
                .entry
                .credential()
                .map(|credential| credential.name().to_owned())
            && let Ok(credential) = keyring::Store::new().await?.get(&name).await
        {
            item.entry.set_credential(Some(credential));
            item.credential_required = false;
        }
        Ok(item)
    }

    pub async fn get_all(&self) -> Result<Vec<Item>, Error> {
        Ok(
            sqlx::query_as("SELECT id, entry, credential_required FROM recovery ORDER BY id")
                .fetch_all(&self.pool)
                .await?,
        )
    }

    pub async fn remove(&self, id: u32) -> Result<(), Error> {
        if sqlx::query("DELETE FROM recovery WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected()
            == 0
        {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn remove_all(&self, ids: &[u32]) -> Result<(), Error> {
        if ids.is_empty() {
            return Ok(());
        }
        let mut transaction = self.pool.begin().await?;
        for id in ids {
            sqlx::query("DELETE FROM recovery WHERE id = ?")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
        }
        transaction.commit().await?;
        Ok(())
    }
}
