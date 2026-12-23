use crate::{
    aria2, database, discovery, download, extractor, history, postprocessing, translation, update,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_repr::{Deserialize_repr, Serialize_repr};
use sqlx::types::Json;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowGeometry {
    #[serde(alias = "Width")]
    width: i32,
    #[serde(alias = "Height")]
    height: i32,
    #[serde(alias = "X")]
    x: i32,
    #[serde(alias = "Y")]
    y: i32,
    #[serde(alias = "IsMaximized")]
    is_maximized: bool,
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(database::Error::Sqlx(error))
    }
}

impl WindowGeometry {
    pub fn new(width: i32, height: i32, is_maximized: bool) -> Self {
        Self {
            width,
            height,
            x: 10,
            y: 10,
            is_maximized,
        }
    }

    pub fn with_position(width: i32, height: i32, x: i32, y: i32, is_maximized: bool) -> Self {
        Self {
            width,
            height,
            x,
            y,
            is_maximized,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn set_width(&mut self, width: i32) {
        self.width = width;
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn set_height(&mut self, height: i32) {
        self.height = height;
    }

    pub fn is_maximized(&self) -> bool {
        self.is_maximized
    }

    pub fn set_is_maximized(&mut self, is_maximized: bool) {
        self.is_maximized = is_maximized;
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            x: 10,
            y: 10,
            is_maximized: false,
        }
    }
}

impl Eq for WindowGeometry {}

impl PartialEq for WindowGeometry {
    fn eq(&self, other: &Self) -> bool {
        self.is_maximized == other.is_maximized
            && (self.is_maximized
                || (self.width == other.width
                    && self.height == other.height
                    && self.x == other.x
                    && self.y == other.y))
    }
}

pub async fn aria2_options() -> Result<aria2::Options, Error> {
    get("aria2_options", aria2::Options::default).await
}

pub async fn automatically_check_for_updates() -> Result<bool, Error> {
    get("automatically_check_for_updates", || true).await
}

pub async fn collapse_sidebar() -> Result<bool, Error> {
    get("collapse_sidebar", || false).await
}

pub async fn discovery_options() -> Result<discovery::Options, Error> {
    get("discovery_options", discovery::Options::default).await
}

pub async fn download_options() -> Result<download::Options, Error> {
    get("download_options", download::Options::default).await
}

pub async fn extractor_options() -> Result<extractor::Options, Error> {
    get("extractor_options", extractor::Options::default).await
}

pub async fn history_options() -> Result<history::Options, Error> {
    get("history_options", history::Options::default).await
}

pub async fn postprocessing_options() -> Result<postprocessing::Options, Error> {
    get("postprocessing_options", postprocessing::Options::default).await
}

pub async fn previous_download_options() -> Result<download::PreviousDownloadOptions, Error> {
    get(
        "previous_download_options",
        download::PreviousDownloadOptions::default,
    )
    .await
}

pub async fn set_aria2_options(value: aria2::Options) -> Result<(), Error> {
    set("aria2_options", value).await
}

pub async fn set_automatically_check_for_updates(value: bool) -> Result<(), Error> {
    set("automatically_check_for_updates", value).await
}

pub async fn set_collapse_sidebar(value: bool) -> Result<(), Error> {
    set("collapse_sidebar", value).await
}

pub async fn set_discovery_options(value: discovery::Options) -> Result<(), Error> {
    set("discovery_options", value).await
}

pub async fn set_download_options(value: download::Options) -> Result<(), Error> {
    set("download_options", value).await
}

pub async fn set_extractor_options(value: extractor::Options) -> Result<(), Error> {
    set("extractor_options", value).await
}

pub async fn set_history_options(value: history::Options) -> Result<(), Error> {
    set("history_options", value).await
}

pub async fn set_postprocessing_options(value: postprocessing::Options) -> Result<(), Error> {
    set("postprocessing_options", value).await
}

pub async fn set_previous_download_options(
    value: download::PreviousDownloadOptions,
) -> Result<(), Error> {
    set("previous_download_options", value).await
}

pub async fn set_show_disclaimer_on_startup(value: bool) -> Result<(), Error> {
    set("show_disclaimer_on_startup", value).await
}

pub async fn set_theme(value: Theme) -> Result<(), Error> {
    set("theme", value).await
}

pub async fn set_translation_options(value: translation::Options) -> Result<(), Error> {
    set("translation_options", value).await
}

pub async fn set_update_options(value: update::Options) -> Result<(), Error> {
    set("update_options", value).await
}

pub async fn set_window_geometry(value: WindowGeometry) -> Result<(), Error> {
    set("window_geometry", value).await
}

pub async fn show_disclaimer_on_startup() -> Result<bool, Error> {
    get("show_disclaimer_on_startup", || true).await
}

pub async fn theme() -> Result<Theme, Error> {
    get("theme", Theme::default).await
}

pub async fn translation_options() -> Result<translation::Options, Error> {
    get("translation_options", translation::Options::default).await
}

pub async fn update_options() -> Result<update::Options, Error> {
    get("update_options", update::Options::default).await
}

pub async fn window_geometry() -> Result<WindowGeometry, Error> {
    get("window_geometry", WindowGeometry::default).await
}

async fn get<T: DeserializeOwned + Send + Unpin + 'static>(
    key: &str,
    default: impl FnOnce() -> T,
) -> Result<T, Error> {
    Ok(sqlx::query_scalar("SELECT value FROM config WHERE key = ?")
        .bind(key)
        .fetch_optional(&database::connect().await?)
        .await?
        .map_or_else(default, |Json(value)| value))
}

async fn set<T: Serialize>(key: &str, value: T) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO config (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(Json(value))
    .execute(&database::connect().await?)
    .await?;
    Ok(())
}
