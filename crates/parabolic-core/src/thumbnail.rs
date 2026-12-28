use crate::network;
use bytes::Bytes;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, PoisonError},
};

pub fn image_bytes(url: &str) -> Bytes {
    static CACHE: LazyLock<Mutex<HashMap<String, Bytes>>> =
        LazyLock::new(|| Mutex::new(HashMap::from([(String::new(), DEFAULT_THUMBNAIL.clone())])));
    static DEFAULT_THUMBNAIL: Bytes =
        Bytes::from_static(include_bytes!("../../../resources/default_thumbnail.jpg"));
    if let Some(bytes) = CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(url)
    {
        return bytes.clone();
    }
    if let Some(bytes) = network::blocking_http_client()
        .ok()
        .and_then(|client| client.get(url).send().ok())
        .filter(|response| response.status() == reqwest::StatusCode::OK)
        .and_then(|response| response.bytes().ok())
        .filter(|bytes| !bytes.is_empty())
    {
        CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(url.to_owned(), bytes.clone());
        return bytes;
    }
    DEFAULT_THUMBNAIL.clone()
}
