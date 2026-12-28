use url::{ParseError, Url};

pub fn normalize(url: &str) -> Option<String> {
    let url = url.trim().trim_matches('"').trim();
    let url = match url.strip_prefix("parabolic://") {
        Some(rest) => format!("https://{rest}"),
        None => url.to_owned(),
    };
    let mut url = match Url::parse(&url) {
        Ok(url) => url,
        Err(ParseError::RelativeUrlWithoutBase) if !url.starts_with(['/', '\\']) => {
            let url = Url::parse(&format!("https://{url}")).ok()?;
            url.domain()?.contains('.').then_some(url)?
        }
        Err(_) => return None,
    };
    if matches!(url.domain(), Some("bilibili.com" | "www.bilibili.com"))
        && let Some((_, path)) = url.path().trim_start_matches('/').split_once('/')
        && path.starts_with("video/")
    {
        url.set_path(&format!("/{path}"));
    }
    Some(url.into())
}
