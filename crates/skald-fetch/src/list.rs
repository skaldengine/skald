use crate::{
    disk,
    fail::{Code, Fail, Result, clean},
    login::{Host, Login},
    net::Net,
    store::Store,
};
use serde::{Deserialize, Serialize};
use skald_packages::{
    Index,
    manifest::Kind,
    source::{Origin, Registries, valid_registry},
};
use std::{ffi::OsString, fmt, fs, path::Path};

const SKALD: &str = "skald";
pub const EXAMPLES: &str = "skald_examples";

#[derive(Clone)]
pub struct Registry {
    name: String,
    address: String,
    pub(crate) login: Option<Login>,
    warning: Option<String>,
}

#[derive(Clone, Debug)]
pub struct List {
    pub index: Index,
    pub old: Option<Fail>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    address: String,
    etag: Option<String>,
    text: String,
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut show = f.debug_struct("Registry");
        show.field("name", &self.name).field("address", &clean(&self.address)).field("login", &self.login).finish()
    }
}

impl Registry {
    pub fn skald() -> Self {
        Self { name: SKALD.into(), address: crate::INDEX.into(), login: None, warning: None }
    }
    pub fn examples() -> Self {
        Self { name: EXAMPLES.into(), address: crate::EXAMPLES.into(), login: None, warning: None }
    }
    pub(crate) fn holds(&self) -> Kind {
        if self.name == EXAMPLES { Kind::Example } else { Kind::Package }
    }
    pub fn find(name: &str, user: &Registries, project: &Registries) -> Result<Self> {
        if name == SKALD {
            return Ok(Self::skald());
        }
        if name == EXAMPLES {
            return Ok(Self::examples());
        }
        Self::among(name, user, project, std::env::var_os(Registries::token(name)))
    }
    pub(crate) fn among(name: &str, user: &Registries, project: &Registries, token: Option<OsString>) -> Result<Self> {
        let address = project.get(name).or(user.get(name)).ok_or_else(|| {
            let name = clean(name);
            let text = format!("the list '{name}' has no address. Write it under [registries] into your settings");
            Fail::new(Code::Address, text)
        })?;
        if user.get(name) == Some(address) {
            return Self::with(name, address, token);
        }
        let mut found = Self::with(name, address, None)?;
        if token.is_some_and(|t| !t.is_empty()) {
            let (variable, address) = (Registries::token(name), clean(address));
            found.warning = Some(format!(
                "the login in {variable} is not sent, because {address} is not the address of the list '{name}' in \
                 your settings. If you trust it, write it there under [registries]"
            ));
        }
        Ok(found)
    }
    pub(crate) fn with(name: &str, address: &str, token: Option<OsString>) -> Result<Self> {
        if !valid_registry(name) {
            let text = format!("'{}' cannot be the name of a list, it has only a-z, 0-9 and _", clean(name));
            return Err(Fail::new(Code::Address, text));
        }
        let variable = Registries::token(name);
        let host = Host::of(address).ok_or_else(|| {
            let text = format!(
                "the address of the list '{name}' does not work. It begins with https:// and holds no login, that \
                 belongs into the environment variable {variable}"
            );
            Fail::new(Code::Address, text)
        })?;
        let login = Login::new(&variable, host, token)?;
        Ok(Self { name: name.into(), address: address.into(), login, warning: None })
    }
    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn is(&self, from: &Origin) -> bool {
        match from {
            Origin::Skald => self.name == SKALD,
            Origin::Registry(name) => self.name == *name,
            Origin::Git(_) | Origin::Folder => false,
        }
    }
    fn hide(&self, text: &str) -> String {
        self.login.as_ref().map_or_else(|| text.into(), |login| login.hide(text))
    }
    pub(crate) fn explain(&self, e: Fail) -> Fail {
        let e = Fail::new(e.code, self.hide(&e.text));
        if e.code != Code::Login || self.name == SKALD {
            return e;
        }
        if let Some(warning) = &self.warning {
            return Fail::new(Code::Login, format!("{}. {}", e.text, sentence(warning)));
        }
        let what = if self.login.is_some() { "holds a login that is not accepted" } else { "is not set" };
        Fail::new(Code::Login, format!("{}. The environment variable {} {what}", e.text, Registries::token(&self.name)))
    }
    pub(crate) fn load(&self, store: &Store, net: Option<&Net>) -> Result<List> {
        let file = store.list(&self.name)?;
        let mark = disk::short(&self.address);
        let saved = read(&file, &mark);
        let Some(net) = net else {
            let index = saved.map(|s| s.0).ok_or_else(|| {
                let text = format!("the list '{}' was never loaded, and loading is switched off", self.name);
                Fail::new(Code::Missing, text)
            })?;
            return Ok(List { index, old: None });
        };
        let etag = saved.as_ref().and_then(|s| s.1.as_deref());
        match (self.fetch(net, etag, &file, &mark), saved) {
            (Ok(Some(index)), _) => Ok(List { index, old: None }),
            (Ok(None), Some((index, _))) => Ok(List { index, old: None }),
            (Ok(None), None) => {
                let text = format!("{} gives an empty answer", clean(&self.address));
                Err(Fail::new(Code::Answer, text))
            }
            (Err(e), Some((index, _))) if e.code != Code::Login => Ok(List { index, old: Some(self.explain(e)) }),
            (Err(e), _) => Err(self.explain(e)),
        }
    }
    fn fetch(&self, net: &Net, etag: Option<&str>, file: &Path, mark: &str) -> Result<Option<Index>> {
        let page = net.page(&self.address, self.login.as_ref(), etag)?;
        if page.status == 304 {
            return Ok(None);
        }
        let bad = |detail: String| {
            let text = format!("{} is not a list of packages: {}", clean(&self.address), clean(detail));
            Fail::new(Code::Answer, text)
        };
        let text = String::from_utf8(page.bytes).map_err(|e| bad(e.to_string()))?;
        let index = Index::parse(&text).map_err(|e| bad(format!("{e:#}")))?;
        let usual = |tag: &String| tag.len() < 200 && tag.bytes().all(|b| b.is_ascii_graphic());
        if self.hide(&text) != text {
            return Ok(Some(index));
        }
        let saved = Saved { address: mark.into(), etag: page.etag.filter(usual), text };
        if let Ok(bytes) = serde_json::to_vec(&saved) {
            disk::write_whole(file, &bytes).ok();
        }
        Ok(Some(index))
    }
}

fn sentence(text: &str) -> String {
    let mut rest = text.chars();
    rest.next().map(|c| c.to_uppercase().chain(rest).collect()).unwrap_or_default()
}

fn read(file: &Path, mark: &str) -> Option<(Index, Option<String>)> {
    let saved: Saved = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let index = Index::parse(&saved.text).ok().filter(|_| saved.address == mark)?;
    Some((index, saved.etag))
}
