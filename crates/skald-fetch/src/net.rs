use crate::{
    fail::{Code, Fail, Result, clean},
    login::{Host, Login},
};
use std::{io, sync::Arc, time::Duration};
use ureq::{
    Agent, Body, Error,
    http::Response,
    tls::{RootCerts, TlsConfig},
};

const MOST_TEXT: u64 = 32 << 20;
const MOST_STEPS: usize = 5;
const LONGEST_TEXT: Duration = Duration::from_secs(120);

pub struct Net {
    agent: Agent,
    local: bool,
    pub(crate) pause: Duration,
}

pub(crate) struct Ask<'a> {
    pub url: &'a str,
    pub login: Option<&'a Login>,
    pub headers: &'a [(&'a str, &'a str)],
    pub limit: Option<Duration>,
}

pub(crate) struct Page {
    pub status: u16,
    pub etag: Option<String>,
    pub bytes: Vec<u8>,
}

impl Default for Net {
    fn default() -> Self {
        Self::new()
    }
}

impl Net {
    pub fn new() -> Self {
        Self::build(false, Duration::from_secs(1))
    }
    #[expect(deprecated, reason = "ring builds without other tools")]
    pub(crate) fn build(local: bool, pause: Duration) -> Self {
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .https_only(!local)
            .http_status_as_error(false)
            .max_redirects(0)
            .user_agent(concat!("skald/", env!("CARGO_PKG_VERSION")))
            .timeout_resolve(Some(Duration::from_secs(10)))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .build();
        Self { agent: config.new_agent(), local, pause }
    }
    fn trusted(&self, url: &str) -> Result<Host> {
        let host = Host::of(url).filter(|h| h.is_safe() || self.local && h.is_here());
        host.ok_or_else(|| {
            let text = format!("'{}' is not a safe address, it begins with https:// and holds no login", clean(url));
            Fail::new(Code::Address, text)
        })
    }
    pub(crate) fn ask(&self, ask: &Ask) -> Result<Response<Body>> {
        let (mut url, mut login) = (ask.url.to_string(), ask.login);
        let mut host = self.trusted(&url)?;
        for _ in 0..=MOST_STEPS {
            let mut request = self.agent.get(&url).config().timeout_global(ask.limit).build();
            for (name, value) in ask.headers {
                request = request.header(*name, *value);
            }
            if let Some(text) = login.and_then(|l| l.header(&host)) {
                request = request.header("Authorization", text);
            }
            let answer = request.call().map_err(|e| of_net(&e, &host))?;
            if !matches!(answer.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                return Ok(answer);
            }
            let to = header(&answer, "location").unwrap_or_default();
            url = follow(&url, &to);
            let next = self.trusted(&url)?;
            if next != host {
                login = None;
            }
            host = next;
        }
        Err(Fail::new(Code::Answer, format!("{} sends us from one address to the next without end", clean(ask.url))))
    }
    pub(crate) fn page(&self, url: &str, login: Option<&Login>, etag: Option<&str>) -> Result<Page> {
        let headers = [("If-None-Match", etag.unwrap_or_default())];
        let headers = &headers[..usize::from(etag.is_some())];
        let mut answer = self.ask(&Ask { url, login, headers, limit: Some(LONGEST_TEXT) })?;
        let status = answer.status().as_u16();
        if status != 304 {
            good(status, url)?;
        }
        let etag = header(&answer, "etag");
        let bytes = answer.body_mut().with_config().limit(MOST_TEXT).read_to_vec().map_err(|e| of_body(&e, url))?;
        Ok(Page { status, etag, bytes })
    }
}

pub(crate) fn header(answer: &Response<Body>, name: &str) -> Option<String> {
    answer.headers().get(name)?.to_str().ok().map(String::from)
}

fn follow(from: &str, to: &str) -> String {
    let start = from.find("://").map_or(0, |i| i + 3);
    let root = from[start..].find(['/', '?', '#']).map_or(from.len(), |i| start + i);
    if to.starts_with("//") {
        return format!("{}{to}", &from[..start.saturating_sub(2)]);
    }
    if to.starts_with('/') {
        return format!("{}{to}", &from[..root]);
    }
    to.into()
}

pub(crate) fn good(status: u16, url: &str) -> Result<()> {
    let url = clean(url);
    let (code, text) = match status {
        200..=299 => return Ok(()),
        401 | 403 => (Code::Login, format!("{url} is not open to us without a valid login ({status})")),
        404 | 410 => (Code::Gone, format!("there is nothing at {url} ({status})")),
        408 | 429 | 500..=599 => {
            (Code::Server, format!("{url} does not work at the moment ({status}). Try again later"))
        }
        _ => (Code::Answer, format!("{url} gives an answer that Skald does not understand ({status})")),
    };
    Err(Fail::new(code, text))
}

fn of_net(e: &Error, host: &Host) -> Fail {
    let (name, e_text) = (host.name(), clean(e));
    match e {
        Error::Tls(_) | Error::Rustls(_) => no_trust(name, &e_text),
        Error::Io(e) if e.kind() == io::ErrorKind::InvalidData => no_trust(name, &e_text),
        Error::Http(_) | Error::Protocol(_) | Error::LargeResponseHeader(..) | Error::BadUri(_) => {
            Fail::new(Code::Answer, format!("{name} gives an answer that Skald does not understand: {e_text}"))
        }
        _ => {
            let text = format!("{name} cannot be reached: {e_text}. Check the connection to the internet");
            Fail::new(Code::Offline, text)
        }
    }
}

fn no_trust(name: &str, detail: &str) -> Fail {
    let text = format!("the connection to {name} is not safe: {detail}. Check date and time of this computer");
    Fail::new(Code::Trust, text)
}

pub(crate) fn of_body(e: &Error, url: &str) -> Fail {
    let (url, text) = (clean(url), clean(e));
    match e {
        Error::BodyExceedsLimit(_) | Error::Decompress(..) => {
            Fail::new(Code::Answer, format!("{url} sends something that cannot be read: {text}"))
        }
        _ => Fail::new(Code::Offline, format!("the connection broke while loading {url}: {text}. Try again")),
    }
}
