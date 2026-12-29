use crate::network;
use bytes::Bytes;
use image::ImageFormat;
use std::{
    collections::HashMap,
    io::Cursor,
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
        .and_then(|bytes| {
            if matches!(image::guess_format(&bytes), Ok(ImageFormat::WebP)) {
                let mut png = Cursor::new(Vec::new());
                image::load_from_memory_with_format(&bytes, ImageFormat::WebP)
                    .and_then(|image| image.write_to(&mut png, ImageFormat::Png))
                    .ok()
                    .map(|()| Bytes::from(png.into_inner()))
            } else {
                Some(bytes)
            }
        })
    {
        CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(url.to_owned(), bytes.clone());
        return bytes;
    }
    DEFAULT_THUMBNAIL.clone()
}
