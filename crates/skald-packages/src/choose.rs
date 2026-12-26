mod result;
mod search;
mod shelf;
mod words;

#[cfg(test)]
mod tests;

use crate::{
    Lock, Locked, Manifest, NAMES, Version, Wish,
    index::{Index, Published},
    source::{Asked, Origin},
    sum::{Commit, Sum},
    valid_name,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SKALD: &str = "skald";
pub const MOST: usize = 256;

pub struct Question<'a> {
    pub packages: &'a BTreeMap<String, Asked>,
    pub lock: &'a Lock,
    pub lists: &'a BTreeMap<String, Index>,
    pub found: &'a BTreeMap<String, Found>,
    pub skald: Version,
    pub native: &'a [&'a str],
    pub update: &'a Update,
    pub untested: bool,
    pub allow_blocked: &'a [Allowed],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub manifest: Manifest,
    pub git: Option<Checkout>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Checkout {
    pub address: String,
    pub commit: Commit,
    pub sum: Sum,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Update {
    #[default]
    Nothing,
    Only(BTreeSet<String>),
    All,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Allowed {
    pub name: String,
    pub version: Version,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub lock: Lock,
    pub picked: Vec<Picked>,
    pub dropped: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Picked {
    pub name: String,
    pub version: Version,
    pub change: Change,
    pub by: Vec<String>,
    pub newer: Option<String>,
    pub warnings: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Same,
    New,
    From(Version),
}

pub fn choose(question: &Question) -> Result<Choice> {
    for name in question.packages.keys() {
        ensure!(valid_name(name), "'{name}' cannot be a package. {NAMES}");
    }
    for (name, found) in question.found {
        let own = &found.manifest.name;
        ensure!(
            own == name,
            "the package for {name} calls itself {own} in its package.toml. Use the same name in both"
        );
    }
    let taken = search::search(question)?;
    Ok(result::result(question, &taken))
}
pub fn problem(p: &Published, skald: Version, native: &[&str]) -> Option<String> {
    shelf::Standing::of((&p.needs, &p.native, &p.works), skald, skald, native).problem(skald)
}
pub fn is_untested(p: &Published, skald: Version, native: &[&str]) -> bool {
    matches!(shelf::Standing::of((&p.needs, &p.native, &p.works), skald, skald, native), shelf::Standing::Untested(_))
}
impl Update {
    pub fn raises(&self, name: &str) -> bool {
        match self {
            Self::Nothing => false,
            Self::Only(names) => names.contains(name),
            Self::All => true,
        }
    }
}
impl TryFrom<String> for Allowed {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        let parts = text.split_once(' ').filter(|p| valid_name(p.0));
        let read = parts.and_then(|(name, version)| Some(Self { name: name.into(), version: Version::of(version)? }));
        read.ok_or_else(|| format!("'{text}' is not the name and whole version of a package, write \"cars 1.2.0\""))
    }
}
impl From<Allowed> for String {
    fn from(it: Allowed) -> Self {
        format!("{} {}", it.name, it.version)
    }
}
impl Picked {
    pub fn reason(&self) -> String {
        let by = self.by.join(", ");
        match self.change {
            Change::Same => "stays as in packages.lock".into(),
            Change::New => format!("new, {by}"),
            Change::From(version) => format!("instead of {version}, {by}"),
        }
    }
}
