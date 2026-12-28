use url::{ParseError, Url};

pub fn normalize(url: &str) -> Option<String> {
    let url = url.trim().trim_matches('"').trim();
    let url = match url.strip_prefix("parabolic://") {
        Some(rest) => format!("https://{rest}"),
        None => url.to_owned(),
    };
    match Url::parse(&url) {
        Ok(_) => Some(url),
        Err(ParseError::RelativeUrlWithoutBase) if !url.starts_with(['/', '\\']) => {
            let url = format!("https://{url}");
            Url::parse(&url)
                .ok()?
                .domain()?
                .contains('.')
                .then_some(url)
        }
        Err(_) => None,
    }
}
