use crate::{
    config::{self, Configure},
    cookies,
};
#[cfg(target_os = "linux")]
use gio::prelude::ProxyResolverExt;
use reqwest::{Proxy, blocking::Client};
use serde::{Deserialize, Serialize};
use std::{
    env,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, PoisonError},
    time::Duration,
};
use url::{ParseError, Url};
#[cfg(target_os = "macos")]
use {
    objc2_core_foundation::{CFNumber, CFString, CFType},
    objc2_system_configuration::{
        SCDynamicStore, kSCPropNetProxiesHTTPEnable, kSCPropNetProxiesHTTPSEnable,
        kSCPropNetProxiesSOCKSEnable, kSCPropNetProxiesSOCKSPort, kSCPropNetProxiesSOCKSProxy,
    },
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    cookies_browser: cookies::Browser,
    cookies_path: PathBuf,
    proxy_url: String,
}

impl Options {
    pub fn cookies_browser(&self) -> cookies::Browser {
        self.cookies_browser
    }

    pub fn set_cookies_browser(&mut self, value: cookies::Browser) {
        self.cookies_browser = value;
    }

    pub fn cookies_path(&self) -> &Path {
        &self.cookies_path
    }

    pub fn set_cookies_path(&mut self, value: impl Into<PathBuf>) {
        self.cookies_path = value.into();
    }

    pub fn has_cookies(&self) -> bool {
        self.cookies_browser != cookies::Browser::None || self.cookies_path.is_file()
    }

    pub fn proxy_url(&self) -> &str {
        &self.proxy_url
    }

    pub fn set_proxy_url(&mut self, value: impl Into<String>) {
        self.proxy_url = value.into();
    }
}

impl Configure for Options {
    const KEY: &str = "network_options";
}

impl Default for Options {
    fn default() -> Self {
        Self {
            cookies_browser: cookies::Browser::None,
            cookies_path: PathBuf::default(),
            proxy_url: String::new(),
        }
    }
}

pub fn blocking_http_client() -> Result<Client, Error> {
    static CLIENT: LazyLock<Mutex<Option<(String, Client)>>> = LazyLock::new(Mutex::default);
    let proxy_url = proxy_url()?;
    let mut cache = CLIENT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((cached_url, client)) = cache.as_ref()
        && *cached_url == proxy_url
    {
        return Ok(client.clone());
    }
    let mut builder = Client::builder()
        .user_agent("NickvisionParabolic")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30));
    if !proxy_url.is_empty() {
        builder = builder.proxy(Proxy::all(
            if let Some(address) = proxy_url.strip_prefix("socks5://") {
                format!("socks5h://{address}")
            } else if let Some(address) = proxy_url.strip_prefix("socks://") {
                format!("socks4://{address}")
            } else {
                proxy_url.to_owned()
            },
        )?);
    }
    let client = builder.build()?;
    *cache = Some((proxy_url, client.clone()));
    Ok(client)
}

pub fn normalize_url(url: &str) -> Option<String> {
    let url = url.trim().trim_matches('"').trim();
    let url = match url.strip_prefix("parabolic://") {
        Some(rest) => format!("https://{rest}"),
        None => url.to_owned(),
    };
    let has_port = starts_with_host_and_port(&url);
    if !has_port {
        match Url::parse(&url) {
            Ok(_) => return Some(url),
            Err(ParseError::RelativeUrlWithoutBase) if !url.starts_with(['/', '\\']) => {}
            Err(_) => return None,
        }
    }
    let url = format!("https://{url}");
    let parsed = Url::parse(&url).ok()?;
    let domain = parsed.domain()?;
    (domain.contains('.') || has_port && domain == "localhost").then_some(url)
}

pub fn proxy_url() -> Result<String, Error> {
    let options = Options::load()?;
    if options.proxy_url().is_empty() {
        Ok(system_proxy_url().unwrap_or_default())
    } else {
        Ok(options.proxy_url().to_owned())
    }
}

pub fn system_proxy_url() -> Option<String> {
    if [
        "ALL_PROXY",
        "all_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ]
    .iter()
    .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        None
    } else {
        platform_proxy_url()
    }
}

#[cfg(target_os = "linux")]
fn platform_proxy_url() -> Option<String> {
    gio::ProxyResolver::default()
        .lookup("https://www.youtube.com", gio::Cancellable::NONE)
        .ok()?
        .first()
        .filter(|url| url.as_str() != "direct://")
        .map(|url| {
            if let Some(address) = url.strip_prefix("socks://") {
                format!("socks5://{address}")
            } else {
                url.to_string()
            }
        })
}

#[cfg(target_os = "macos")]
fn platform_proxy_url() -> Option<String> {
    let proxies = SCDynamicStore::proxies(None)?;
    let proxies = unsafe { proxies.cast_unchecked::<CFString, CFType>() };
    if unsafe { [kSCPropNetProxiesHTTPEnable, kSCPropNetProxiesHTTPSEnable] }
        .into_iter()
        .any(|key| {
            proxies
                .get(key)
                .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i32())
                == Some(1)
        })
        || proxies
            .get(unsafe { kSCPropNetProxiesSOCKSEnable })
            .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i32())
            != Some(1)
    {
        return None;
    }
    Some(format!(
        "socks5://{}:{}",
        proxies
            .get(unsafe { kSCPropNetProxiesSOCKSProxy })?
            .downcast_ref::<CFString>()?,
        proxies
            .get(unsafe { kSCPropNetProxiesSOCKSPort })
            .and_then(|value| value.downcast_ref::<CFNumber>()?.as_i32())
            .unwrap_or(1080)
    ))
}

#[cfg(windows)]
fn platform_proxy_url() -> Option<String> {
    let settings = windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    if settings.get_u32("ProxyEnable").ok()? == 0 {
        return None;
    }
    let server = settings.get_string("ProxyServer").ok()?;
    if server
        .split(';')
        .any(|entry| entry.trim().starts_with("https="))
    {
        return None;
    }
    server
        .split(';')
        .find_map(|entry| entry.trim().strip_prefix("socks="))
        .map(|address| format!("socks4://{}", address.trim_start_matches("socks://")))
}

fn starts_with_host_and_port(url: &str) -> bool {
    url.split(['/', '?', '#'])
        .next()
        .and_then(|authority| authority.rsplit_once(':'))
        .is_some_and(|(host, port)| {
            (host.contains('.') || host.eq_ignore_ascii_case("localhost"))
                && !host.contains(':')
                && port.parse::<u16>().is_ok()
        })
}
