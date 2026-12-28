use crate::config;
use reqwest::{Proxy, blocking::Client};
use std::{
    sync::{LazyLock, Mutex, PoisonError},
    time::Duration,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
}

pub fn blocking_client() -> Result<Client, Error> {
    static CLIENT: LazyLock<Mutex<Option<(String, Client)>>> = LazyLock::new(Mutex::default);
    let options = config::extractor_options()?;
    let mut cache = CLIENT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((proxy_url, client)) = cache.as_ref()
        && proxy_url == options.proxy_url()
    {
        return Ok(client.clone());
    }
    let mut builder = Client::builder()
        .user_agent("NickvisionParabolic")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30));
    if !options.proxy_url().is_empty() {
        builder = builder.proxy(Proxy::all(
            if let Some(address) = options.proxy_url().strip_prefix("socks5://") {
                format!("socks5h://{address}")
            } else if let Some(address) = options.proxy_url().strip_prefix("socks://") {
                format!("socks4://{address}")
            } else {
                options.proxy_url().to_owned()
            },
        )?);
    }
    let client = builder.build()?;
    *cache = Some((options.proxy_url().to_owned(), client.clone()));
    Ok(client)
}
