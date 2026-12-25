use crate::{Wish, valid_name};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "toml::Value")]
pub enum Asked {
    Listed { version: Wish, from: Option<String> },
    Git { address: String, at: At },
    Folder(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    Tag(String),
    Rev(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Origin {
    Skald,
    Registry(String),
    Git(String),
    Folder,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "BTreeMap<String, String>")]
pub struct Registries(BTreeMap<String, String>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    version: Option<Wish>,
    from: Option<String>,
    git: Option<String>,
    tag: Option<String>,
    rev: Option<String>,
    path: Option<String>,
}

pub fn valid_registry(name: &str) -> bool {
    valid_name(name) && !["folder", "git"].contains(&name)
}
impl Registries {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
    pub fn token(name: &str) -> String {
        format!("SKALD_TOKEN_{}", name.to_ascii_uppercase())
    }
}
impl At {
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Tag(tag) => Some(tag),
            Self::Rev(_) => None,
        }
    }
}
impl TryFrom<BTreeMap<String, String>> for Registries {
    type Error = String;
    fn try_from(lists: BTreeMap<String, String>) -> Result<Self, String> {
        for (name, address) in &lists {
            if !valid_registry(name) {
                return Err(format!(
                    "'{name}' cannot be the name of a list, it has only a-z, 0-9 and _, and is not skald, engine, \
                     game, folder or git"
                ));
            }
            let host = address.strip_prefix("https://").and_then(|t| t.split('/').next()).unwrap_or_default();
            if host.contains('@') {
                let token = Self::token(name);
                return Err(format!(
                    "the address of the list '{name}' has a login in it. Take it out and put it into the environment \
                     variable {token}"
                ));
            }
            if host.is_empty() || address.contains(char::is_whitespace) {
                return Err(format!("the address of the list '{name}' begins with https:// and has no spaces"));
            }
        }
        Ok(Self(lists))
    }
}
impl Asked {
    pub fn wish(&self) -> Option<&Wish> {
        match self {
            Self::Listed { version, .. } => Some(version),
            Self::Git { .. } | Self::Folder(_) => None,
        }
    }
}
fn git_address(text: &str) -> Result<String, String> {
    let host = text.strip_prefix("https://").and_then(|t| t.split('/').next()).unwrap_or_default();
    if host.contains('@') {
        return Err("write no name or password into the address, Git keeps them itself".into());
    }
    let known = ["https://", "ssh://", "git@"].iter().any(|s| text.starts_with(*s) && text.len() > s.len());
    if known && !text.contains(char::is_whitespace) {
        return Ok(text.into());
    }
    Err(format!("'{text}' is not an address for Git, it begins with https://, ssh:// or git@"))
}
fn point(text: String) -> Result<String, String> {
    if text.is_empty() || text.starts_with('-') || text.contains(char::is_whitespace) {
        return Err(format!("'{text}' is not the name of a tag or commit"));
    }
    Ok(text)
}
impl TryFrom<toml::Value> for Asked {
    type Error = String;
    fn try_from(value: toml::Value) -> Result<Self, String> {
        if let toml::Value::String(text) = &value {
            let version = Wish::of(text)
                .ok_or_else(|| format!("'{text}' is not a version, write one to three numbers: \"1.2\""))?;
            return Ok(Self::Listed { version, from: None });
        }
        let t: Table = value.try_into().map_err(|e: toml::de::Error| e.message().to_string())?;
        match (t.version, t.from, t.git, t.tag, t.rev, t.path) {
            (Some(version), from, None, None, None, None) => {
                let from = from.filter(|n| n != "skald");
                if let Some(name) = from.as_ref().filter(|n| !valid_registry(n)) {
                    return Err(format!("from = '{name}' cannot be the name of a list, it has only a-z, 0-9 and _"));
                }
                Ok(Self::Listed { version, from })
            }
            (None, None, Some(git), Some(tag), None, None) => {
                Ok(Self::Git { address: git_address(&git)?, at: At::Tag(point(tag)?) })
            }
            (None, None, Some(git), None, Some(rev), None) => {
                Ok(Self::Git { address: git_address(&git)?, at: At::Rev(point(rev)?) })
            }
            (None, None, None, None, None, Some(path)) if !path.is_empty() => Ok(Self::Folder(path)),
            _ => Err("write a version, or { version, from }, { git, tag }, { git, rev } or { path }".into()),
        }
    }
}
impl TryFrom<String> for Origin {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        match text.as_str() {
            "skald" => Ok(Self::Skald),
            "folder" => Ok(Self::Folder),
            _ => match text.strip_prefix("git ") {
                Some(address) => git_address(address).map(Self::Git),
                None if valid_registry(&text) => Ok(Self::Registry(text)),
                None => Err(format!("from = '{text}' is no place for a package")),
            },
        }
    }
}
impl From<Origin> for String {
    fn from(origin: Origin) -> Self {
        origin.to_string()
    }
}
impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Skald => f.write_str("skald"),
            Self::Folder => f.write_str("folder"),
            Self::Registry(name) => f.write_str(name),
            Self::Git(address) => write!(f, "git {address}"),
        }
    }
}
