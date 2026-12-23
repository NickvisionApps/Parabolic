use bytes::Bytes;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, PoisonError},
    time::Duration,
};

pub async fn image_bytes(url: &str) -> Bytes {
    static CACHE: LazyLock<Mutex<HashMap<String, Bytes>>> =
        LazyLock::new(|| Mutex::new(HashMap::from([(String::new(), DEFAULT_THUMBNAIL.clone())])));
    static CLIENT: LazyLock<Option<reqwest::Client>> = LazyLock::new(|| {
        reqwest::Client::builder()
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
    match async {
        CLIENT
            .as_ref()?
            .get(url)
            .send()
            .await
            .ok()
            .filter(|response| response.status() == reqwest::StatusCode::OK)?
            .bytes()
            .await
            .ok()
            .filter(|bytes| !bytes.is_empty())
    }
    .await
    {
        Some(bytes) => {
            CACHE
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(url.to_owned(), bytes.clone());
            bytes
        }
        None => DEFAULT_THUMBNAIL.clone(),
    }
}
