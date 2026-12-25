use crate::{
    Version, Wish,
    manifest::{Kind, known},
    sum::{Sha256, Sum},
    valid_name,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub format: u32,
    #[serde(default)]
    pub packages: Vec<Listed>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Listed {
    pub name: String,
    pub owner: String,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub home: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    pub versions: Vec<Published>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Published {
    pub version: Version,
    pub sum: Sum,
    pub archive: Archive,
    #[serde(default)]
    pub official: bool,
    #[serde(default)]
    pub needs: BTreeMap<String, Wish>,
    #[serde(default)]
    pub works: Vec<Wish>,
    #[serde(default)]
    pub native: Vec<String>,
    #[serde(default)]
    pub brings: BTreeMap<String, u32>,
    #[serde(default)]
    pub uses: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Archive {
    pub url: String,
    pub size: u64,
    pub sha256: Sha256,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub name: String,
    pub owner: String,
    #[serde(default)]
    pub version: Vec<Release>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: Version,
    pub sum: Sum,
    pub source: Supplier,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub works: Vec<Wish>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Supplier {
    Official,
    Address(String),
}
#[derive(Deserialize)]
struct Head {
    format: u32,
}

impl Index {
    pub fn parse(text: &str) -> Result<Self> {
        Self::read(text).context("the list of packages cannot be read")
    }
    fn read(text: &str) -> Result<Self> {
        known(serde_json::from_str::<Head>(text)?.format, FORMAT)?;
        let index: Self = serde_json::from_str(text)?;
        let mut names = HashSet::new();
        for p in &index.packages {
            ensure!(names.insert(p.name.as_str()), "the package '{}' is there twice", p.name);
            check(&p.name, p.versions.iter().map(|v| v.version))?;
            for v in &p.versions {
                let url = &v.archive.url;
                ensure!(url.starts_with("https://"), "{} {}: '{url}' does not begin with https://", p.name, v.version);
            }
        }
        Ok(index)
    }
    pub fn get(&self, name: &str) -> Option<&Listed> {
        self.packages.iter().find(|p| p.name == name)
    }
}
impl Record {
    pub fn parse(text: &str) -> Result<Self> {
        let record: Self = toml::from_str(text)?;
        check(&record.name, record.version.iter().map(|v| v.version))?;
        Ok(record)
    }
}
fn check(name: &str, versions: impl Iterator<Item = Version>) -> Result<()> {
    ensure!(valid_name(name), "'{name}' cannot be a package, a name has only a-z, 0-9 and _, and is not 'skald'");
    let mut seen = HashSet::new();
    for v in versions {
        ensure!(seen.insert(v.0), "{name} {v} is there twice");
    }
    Ok(())
}
impl TryFrom<String> for Supplier {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        match text.as_str() {
            "official" => Ok(Self::Official),
            t if t.starts_with("https://") => Ok(Self::Address(text)),
            _ => Err(format!("source = '{text}' is neither official nor an address with https://")),
        }
    }
}
impl From<Supplier> for String {
    fn from(supplier: Supplier) -> Self {
        match supplier {
            Supplier::Official => "official".into(),
            Supplier::Address(url) => url,
        }
    }
}
