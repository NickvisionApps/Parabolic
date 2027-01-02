use crate::network;
use bytes::Bytes;
use image::ImageFormat;
use resvg::{tiny_skia, usvg};
use std::{
    collections::HashMap,
    io::Cursor,
    sync::{LazyLock, Mutex, PoisonError},
};

pub fn image_bytes(url: &str) -> Bytes {
    const MAX_SVG_SIZE: u32 = 4096;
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
        .and_then(|bytes| {
            if let Ok(format) = image::guess_format(&bytes) {
                if format == ImageFormat::Png || format == ImageFormat::Jpeg {
                    return Some(bytes);
                }
                let mut png = Cursor::new(Vec::new());
                image::load_from_memory_with_format(&bytes, format)
                    .and_then(|image| image.write_to(&mut png, ImageFormat::Png))
                    .ok()?;
                return Some(Bytes::from(png.into_inner()));
            }
            let tree = usvg::Tree::from_data_nested(
                &bytes,
                &usvg::Options::default(),
                &usvg::Resolvers {
                    font: &usvg::FontdbResolver::system(),
                    ..usvg::Resolvers::default()
                },
            )
            .ok()?;
            let size = tree.size().to_int_size();
            if size.width() > MAX_SVG_SIZE || size.height() > MAX_SVG_SIZE {
                return None;
            }
            let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())?;
            resvg::render(
                &tree,
                tiny_skia::Transform::identity(),
                &mut pixmap.as_mut(),
            );
            pixmap.encode_png().ok().map(Bytes::from)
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
