use crate::{
    Version,
    manifest::known,
    source::Origin,
    sum::{Commit, Sum},
    valid_name,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

pub const FILE: &str = "packages.lock";
pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    pub format: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package: Vec<Locked>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Locked {
    pub name: String,
    pub version: Version,
    pub from: Origin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<Commit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sum: Option<Sum>,
}
#[derive(Deserialize)]
struct Head {
    format: u32,
}

impl Default for Lock {
    fn default() -> Self {
        Self { format: FORMAT, package: vec![] }
    }
}
impl Lock {
    pub fn parse(text: &str) -> Result<Self> {
        Self::read(text).with_context(|| format!("error in {FILE}, which only Skald writes"))
    }
    fn read(text: &str) -> Result<Self> {
        known(toml::from_str::<Head>(text)?.format, FORMAT)?;
        let lock: Self = toml::from_str(text)?;
        lock.check()?;
        Ok(lock)
    }
    pub fn text(&self) -> Result<String> {
        self.check()?;
        let mut lock = self.clone();
        lock.package.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(toml::to_string(&lock)?)
    }
    pub fn get(&self, name: &str) -> Option<&Locked> {
        self.package.iter().find(|p| p.name == name)
    }
    fn check(&self) -> Result<()> {
        for (i, p) in self.package.iter().enumerate() {
            let name = &p.name;
            ensure!(valid_name(name), "'{name}' cannot be the name of a package");
            ensure!(self.package[..i].iter().all(|o| o.name != *name), "the package '{name}' is there twice");
            let git = matches!(p.from, Origin::Git(_));
            ensure!(
                p.commit.is_some() == git,
                "the package '{name}' needs a commit if it comes from Git, and only then"
            );
            ensure!(p.tag.is_none() || git, "the package '{name}' has a tag, but only one from Git can have it");
            let loose = p.from == Origin::Folder;
            ensure!(p.sum.is_none() == loose, "the package '{name}' needs a sum unless it is a folder");
        }
        Ok(())
    }
}
impl Locked {
    pub fn folder(&self) -> Option<String> {
        Some(format!("{}-{}-{}", self.name, self.version, self.sum.as_ref()?.short()))
    }
}
