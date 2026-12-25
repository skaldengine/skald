use crate::fail::{Code, Fail, Result};
use std::{ffi::OsString, fmt};
use ureq::http::Uri;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Host {
    scheme: String,
    name: String,
    port: u16,
}

impl Host {
    pub(crate) fn of(url: &str) -> Option<Self> {
        let uri: Uri = url.parse().ok()?;
        let scheme = uri.scheme_str()?.to_ascii_lowercase();
        let authority = uri.authority()?;
        if authority.as_str().contains('@') || authority.host().is_empty() {
            return None;
        }
        let usual = if scheme == "https" { 443 } else { 80 };
        let port = authority.port_u16().unwrap_or(usual);
        Some(Self { scheme, name: authority.host().to_ascii_lowercase(), port })
    }
    pub(crate) fn is_safe(&self) -> bool {
        self.scheme == "https"
    }
    pub(crate) fn is_here(&self) -> bool {
        self.scheme == "http" && matches!(self.name.as_str(), "127.0.0.1" | "localhost")
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone)]
pub(crate) struct Login {
    host: Host,
    token: String,
}

impl Login {
    pub(crate) fn new(variable: &str, host: Host, token: Option<OsString>) -> Result<Option<Self>> {
        let Some(token) = token else { return Ok(None) };
        let token = token.to_str().map(str::trim).unwrap_or("\0");
        if token.is_empty() {
            return Ok(None);
        }
        if !token.bytes().all(|b| b.is_ascii_graphic()) {
            let text = format!("{variable} does not hold a login: it is one word without spaces and line breaks");
            return Err(Fail::new(Code::Login, text));
        }
        Ok(Some(Self { host, token: token.into() }))
    }
    pub(crate) fn hide(&self, text: &str) -> String {
        text.replace(&self.token, "…")
    }
    pub(crate) fn header(&self, host: &Host) -> Option<String> {
        (self.host == *host).then(|| format!("Bearer {}", self.token))
    }
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login").field("host", &self.host).finish_non_exhaustive()
    }
}

pub(crate) fn variable(list: &str) -> String {
    format!("SKALD_TOKEN_{}", list.to_ascii_uppercase())
}
