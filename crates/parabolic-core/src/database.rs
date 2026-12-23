use crate::info;
use sqlx::{SqlitePool, migrate::MigrateError, sqlite::SqliteConnectOptions};
use std::io;
use tokio::{fs, sync::OnceCell};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Migrate(#[from] MigrateError),
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
}

pub async fn connect() -> Result<SqlitePool, Error> {
    static POOL: OnceCell<SqlitePool> = OnceCell::const_new();
    POOL.get_or_try_init(|| async {
        let directory = dirs::config_dir().unwrap_or_default().join(info::APP_NAME);
        fs::create_dir_all(&directory).await?;
        let pool = SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(directory.join("parabolic.db"))
                .create_if_missing(true),
        )
        .await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(pool)
    })
    .await
    .cloned()
}
