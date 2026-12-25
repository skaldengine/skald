mod archives;
mod downloads;
mod git;
mod github;
mod lists;
mod logins;
mod server;
mod store;
mod tree;
mod zips;

use crate::{Code, Git, Loader, Net, Progress, Registry, Store, disk::hex, fail::Fail};
use sha2::{Digest, Sha256};
use skald_packages::{Locked, Version, index::Archive, source::Origin, sum::Sum};
use std::{
    fs,
    ops::ControlFlow,
    path::{Path, PathBuf},
    time::Duration,
};
use zips::Item;

pub const TOKEN: &str = "t0ps3cret-0123456789";

pub struct Place(pub PathBuf);

impl Place {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-fetch-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    pub fn files(&self) -> Vec<(String, Vec<u8>)> {
        let mut all = vec![];
        gather(&self.0, &self.0, &mut all);
        all.sort();
        all
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn gather(root: &Path, dir: &Path, all: &mut Vec<(String, Vec<u8>)>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            gather(root, &path, all);
        } else {
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            all.push((name, fs::read(&path).unwrap()));
        }
    }
}

fn sum_of(files: &[(String, Vec<u8>)]) -> Sum {
    let mut files = files.to_vec();
    files.sort();
    let list: String = files.iter().map(|(name, data)| format!("{}  {name}\n", hex(&Sha256::digest(data)))).collect();
    Sum::try_from(format!("h1:{}", hex(&Sha256::digest(list.as_bytes())))).unwrap()
}

pub fn sum(dir: &Path) -> anyhow::Result<Sum> {
    let mut all = vec![];
    gather(dir, dir, &mut all);
    Ok(sum_of(&all))
}

pub fn calm(_: Progress) -> ControlFlow<()> {
    ControlFlow::Continue(())
}

pub fn package(name: &str, version: &str) -> Vec<Item> {
    let about = format!("format = 2\nname = \"{name}\"\nversion = \"{version}\"\n");
    let noise: Vec<u8> = (0..40_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    vec![
        Item::new("package.toml", about),
        Item::new("scripts/init.luau", "return {}\n"),
        Item::new("models/lamp.skraw", noise),
    ]
}

pub fn locked(name: &str, version: &str, from: Origin, items: &[Item]) -> Locked {
    let files: Vec<_> = items.iter().map(|i| (i.name.clone(), i.data.clone())).collect();
    let version = Version::of(version).unwrap();
    Locked { name: name.into(), version, from, commit: None, sum: Some(sum_of(&files)) }
}

pub fn archive(url: &str, bytes: &[u8]) -> Archive {
    let sha256 = hex(&Sha256::digest(bytes)).try_into().unwrap();
    Archive { url: url.into(), size: bytes.len() as u64, sha256 }
}

pub struct Bench {
    pub place: Place,
    pub store: Store,
    pub net: Net,
    pub git: Git,
}

impl Bench {
    pub fn new(name: &str) -> Self {
        let place = Place::new(name);
        let store = Store::at(place.0.join("store"));
        let net = Net::build(true, Duration::from_millis(5));
        Self { place, store, net, git: Git::build("git", "file:http:https:ssh", "https://github.com") }
    }
    pub fn loader(&self) -> Loader<'_> {
        Loader { store: &self.store, net: Some(&self.net), git: &self.git, sum: &sum, watch: &calm }
    }
    pub fn offline(&self) -> Loader<'_> {
        Loader { net: None, ..self.loader() }
    }
    pub fn installed(&self) -> Vec<String> {
        let all = fs::read_dir(self.store.root()).into_iter().flatten().flatten();
        let names = all.map(|e| e.file_name().into_string().unwrap());
        names.filter(|n| !n.starts_with('.')).collect()
    }
    pub fn leftovers(&self) -> Vec<String> {
        let names = self.place.files().into_iter().map(|f| f.0);
        names.filter(|n| n.starts_with("store/.work/") && !n.ends_with(".lock")).collect()
    }
}

pub fn studio(server: &server::Server, token: Option<&str>) -> Registry {
    Registry::with("studio", &format!("{}/index.json", server.url), token.map(Into::into)).unwrap()
}

pub fn from_studio() -> Origin {
    Origin::Registry("studio".into())
}

pub fn failed<T>(result: Result<T, Fail>) -> (Code, String) {
    let e = result.err().expect("it was accepted");
    (e.code, e.text)
}
