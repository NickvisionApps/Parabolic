use bytes::Bytes;
use reqwest::blocking::Client;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, PoisonError},
    time::Duration,
};

pub fn image_bytes(url: &str) -> Bytes {
    static CACHE: LazyLock<Mutex<HashMap<String, Bytes>>> =
        LazyLock::new(|| Mutex::new(HashMap::from([(String::new(), DEFAULT_THUMBNAIL.clone())])));
    static CLIENT: LazyLock<Option<Client>> = LazyLock::new(|| {
        Client::builder()
            .user_agent("NickvisionParabolic")
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(30))
            .build()
            .ok()
    });
    static DEFAULT_THUMBNAIL: Bytes =
        Bytes::from_static(include_bytes!("../../../resources/default_thumbnail.jpg"));
    if let Some(bytes) = CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(url)
    {
        return bytes.clone();
    }
    if let Some(client) = CLIENT.as_ref() {
        let bytes = client
            .get(url)
            .send()
            .ok()
            .filter(|response| response.status() == reqwest::StatusCode::OK)
            .and_then(|response| response.bytes().ok())
            .filter(|bytes| !bytes.is_empty());
        if let Some(bytes) = bytes {
            CACHE
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(url.to_owned(), bytes.clone());
            return bytes;
        }
    }
    DEFAULT_THUMBNAIL.clone()
}
