use anyhow::{Context, Result};
use serde::Deserialize;
use skald_core::files::{MARK, personal};
use skald_fetch::{Git, Loader, Net, Progress, Registry, Store};
use skald_packages::{
    Index, Locked,
    choose::SKALD,
    index::Archive,
    source::{At, Registries},
};
use std::{
    fs,
    ops::ControlFlow,
    path::{Path, PathBuf},
};

pub struct Got {
    pub index: Index,
    pub warnings: Vec<String>,
}
pub trait Source {
    fn names(&self) -> Vec<String>;
    fn list(&self, name: &str) -> Result<Got>;
    fn picture(&self, list: &str, url: &str) -> Result<PathBuf>;
    fn from_list(&self, list: &str, locked: &Locked, archive: &Archive) -> Result<PathBuf>;
    fn from_git(&self, name: &str, address: &str, at: &At) -> Result<(PathBuf, Locked)>;
    fn from_lock(&self, locked: &Locked) -> Result<PathBuf>;
}

pub struct Online {
    store: Store,
    net: Net,
    pub git: Git,
    user: Registries,
    project: Registries,
}
impl Online {
    pub fn open(store: &Path, project: &Path) -> Result<Self> {
        Ok(Self {
            store: Store::at(store),
            net: Net::new(),
            git: Git::new(),
            user: registries(&settings())?,
            project: registries(&project.join(MARK))?,
        })
    }
    fn registry(&self, name: &str) -> Result<Registry> {
        Ok(Registry::find(name, &self.user, &self.project)?)
    }
    fn loader(&self) -> Loader<'_> {
        Loader { store: &self.store, net: Some(&self.net), git: &self.git, watch: &go_on }
    }
}
impl Source for Online {
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.user.names().chain(self.project.names()).map(String::from).collect();
        names.sort();
        names.dedup();
        names.insert(0, SKALD.into());
        names
    }
    fn list(&self, name: &str) -> Result<Got> {
        let registry = self.registry(name)?;
        let list = self.loader().list(&registry)?;
        let old = list.old.map(|why| format!("{why}. What was loaded last is used instead"));
        Ok(Got { index: list.index, warnings: registry.warning().map(String::from).into_iter().chain(old).collect() })
    }
    fn picture(&self, list: &str, url: &str) -> Result<PathBuf> {
        Ok(self.loader().picture(&self.registry(list)?, url)?)
    }
    fn from_list(&self, list: &str, locked: &Locked, archive: &Archive) -> Result<PathBuf> {
        Ok(self.loader().from_list(&self.registry(list)?, locked, archive)?)
    }
    fn from_git(&self, name: &str, address: &str, at: &At) -> Result<(PathBuf, Locked)> {
        Ok(self.loader().from_git(name, address, at)?)
    }
    fn from_lock(&self, locked: &Locked) -> Result<PathBuf> {
        Ok(self.loader().from_lock(locked)?)
    }
}
fn go_on(_: Progress) -> ControlFlow<()> {
    ControlFlow::Continue(())
}
pub fn settings() -> PathBuf {
    personal::notes().join("settings.toml")
}
pub fn registries(file: &Path) -> Result<Registries> {
    #[derive(Deserialize)]
    struct Told {
        #[serde(default)]
        registries: Registries,
    }
    let Ok(text) = fs::read_to_string(file) else { return Ok(Registries::default()) };
    let told: Told = toml::from_str(&text).with_context(|| format!("error in {}", file.display()))?;
    Ok(told.registries)
}
