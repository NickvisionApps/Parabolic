use url::{ParseError, Url};

pub fn normalize(url: &str) -> Option<String> {
    match Url::parse(url) {
        Ok(_) => Some(url.to_owned()),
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
