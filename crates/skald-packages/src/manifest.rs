use crate::{ENGINE, NAMES, Version, Wish, valid_name};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt};

pub const FORMAT: u32 = 2;
pub const NATIVE: &[&str] = &["cars"];
pub const USES: &[&str] = &["network"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(default = "first")]
    pub format: u32,
    pub name: String,
    pub version: Version,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub licence: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub home: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub native: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub needs: BTreeMap<String, Wish>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Kind {
    #[default]
    Package,
    Example,
    Other(String),
}
#[derive(Deserialize)]
struct Head {
    #[serde(default = "first")]
    format: u32,
    #[serde(default)]
    kind: Kind,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self> {
        Self::of(text, &Kind::Package)
    }
    pub fn of(text: &str, wanted: &Kind) -> Result<Self> {
        let head: Head = toml::from_str(text)?;
        known(head.format, FORMAT)?;
        match head.kind {
            kind if kind == *wanted => {}
            Kind::Package => bail!("this is a package and no example, take it into a game with 'skald package add'"),
            Kind::Example => bail!("this is an example and no package, begin a game with it: skald new --example"),
            kind => bail!("this Skald does not know packages of the kind '{kind}', take a newer Skald"),
        }
        let m: Self = toml::from_str(text)?;
        ensure!(valid_name(&m.name), "'{}' cannot be a package. {NAMES}", m.name);
        if let Some(u) = m.uses.iter().find(|u| !USES.contains(&u.as_str())) {
            bail!("this Skald does not know uses = [\"{u}\"], only {}", USES.join(", "));
        }
        Ok(m)
    }
    pub fn engine(&self) -> Version {
        if self.format < 2 { ENGINE } else { skald() }
    }
    pub fn may_use_network(&self) -> bool {
        self.format < 2 || self.uses.iter().any(|u| u == "network")
    }
    pub(crate) fn suits(&self) -> Result<()> {
        let (name, have) = (&self.name, self.engine());
        if let Some(w) = self.needs.get("skald") {
            let older = self.format >= 2 && w.floor() < have;
            ensure!(older || w.takes(have), "the package '{name}' needs skald {w}, this is {have}");
        }
        for n in &self.native {
            let there = NATIVE.contains(&n.as_str());
            ensure!(there, "the package '{name}' switches on '{n}' with native, which Skald {} does not have", skald());
        }
        Ok(())
    }
}
pub fn skald() -> Version {
    let text = env!("CARGO_PKG_VERSION").split(['-', '+']).next().unwrap_or_default();
    Version::of(text).expect("the version of Skald has three numbers")
}
pub(crate) fn known(format: u32, newest: u32) -> Result<()> {
    ensure!(format > 0, "format = 0 does not exist, the first one is 1");
    ensure!(format <= newest, "this file has the format {format}, this Skald reads up to {newest}. Take a newer Skald");
    Ok(())
}
fn first() -> u32 {
    1
}
fn is_usual(kind: &Kind) -> bool {
    *kind == Kind::Package
}
impl From<String> for Kind {
    fn from(text: String) -> Self {
        match text.as_str() {
            "package" => Self::Package,
            "example" => Self::Example,
            _ => Self::Other(text),
        }
    }
}
impl From<Kind> for String {
    fn from(kind: Kind) -> Self {
        kind.to_string()
    }
}
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Package => "package",
            Self::Example => "example",
            Self::Other(text) => text,
        })
    }
}
