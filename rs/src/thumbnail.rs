use bytes::Bytes;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    url: String,
}

impl Image {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }

    pub async fn bytes(&self) -> Bytes {
        static CACHE: LazyLock<Mutex<HashMap<String, Bytes>>> = LazyLock::new(|| {
            Mutex::new(HashMap::from([(String::new(), DEFAULT_THUMBNAIL.clone())]))
        });
        static CLIENT: LazyLock<Option<reqwest::Client>> = LazyLock::new(|| {
            reqwest::Client::builder()
                .user_agent("NickvisionParabolic")
                .connect_timeout(Duration::from_secs(15))
                .timeout(Duration::from_secs(30))
                .build()
                .ok()
        });
        static DEFAULT_THUMBNAIL: Bytes = Bytes::from_static(include_bytes!(
            "../../resources/default_thumbnail.jpg"
        ));
        if let Some(bytes) = CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&self.url)
        {
            return bytes.clone();
        }
        match async {
            CLIENT
                .as_ref()?
                .get(&self.url)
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
                    .insert(self.url.clone(), bytes.clone());
                bytes
            }
            None => DEFAULT_THUMBNAIL.clone(),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}
