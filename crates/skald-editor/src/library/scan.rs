use super::{
    desk::Desk,
    packs::{self, Pack},
    thumbs::Thumbs,
};
use crate::asset::{Asset, AssetKind};
use skald_core::{assets::Assets, files::Workspace};
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    thread::JoinHandle,
};

#[derive(Clone, Debug)]
pub struct Entry {
    pub asset: Asset,
    pub file: PathBuf,
    pub bytes: u64,
    pub stamp: u64,
    pub own: bool,
    pub path: Option<String>,
    pub pack: Option<String>,
}
pub(super) type All = BTreeMap<AssetKind, BTreeMap<String, Entry>>;
pub(super) struct Found {
    pub all: All,
    pub packs: Vec<Pack>,
}

#[derive(Default)]
pub struct Library {
    pub all: All,
    pub packs: Vec<Pack>,
    pub thumbs: Thumbs,
    pub desk: Desk,
    paths: BTreeMap<String, Asset>,
    job: Option<JoinHandle<Found>>,
    stale: bool,
    pub round: u64,
}
impl Library {
    pub fn new(dir: PathBuf) -> Self {
        Self { thumbs: Thumbs::new(dir), stale: true, ..Default::default() }
    }
    pub fn again(&mut self) {
        self.stale = true;
        self.desk.index.again();
    }
    pub fn pump(&mut self, a: Option<&Assets>) {
        if let Some(j) = self.job.take_if(|j| j.is_finished())
            && let Ok(Found { all, packs }) = j.join()
        {
            self.thumbs.outdated(&self.all, &all);
            let entries = all.values().flat_map(|m| m.values());
            self.paths = entries.filter_map(|e| Some((e.path.clone()?, e.asset.clone()))).collect();
            (self.all, self.packs) = (all, packs);
            self.round += 1;
        }
        if let Some(a) = a.filter(|_| self.stale && self.job.is_none()) {
            self.stale = false;
            let a = a.clone();
            let work = move || {
                crate::data::learn(&a.packs);
                scan(&a)
            };
            self.job = std::thread::Builder::new().name("library".into()).spawn(work).ok();
        }
        self.thumbs.pump();
    }
    pub fn busy(&self) -> bool {
        self.job.is_some() || self.desk.index.busy()
    }
    pub fn get(&self, a: &Asset) -> Option<&Entry> {
        self.all.get(&a.kind)?.get(&a.name)
    }
    pub fn at(&self, path: &str) -> Option<&Entry> {
        self.get(self.paths.get(path)?)
    }
    pub fn has(&self, k: AssetKind, n: &str) -> bool {
        self.round == 0 || self.all.get(&k).is_some_and(|s| s.contains_key(n))
    }
    pub fn names(&self, k: AssetKind) -> impl Iterator<Item = &str> {
        self.all.get(&k).into_iter().flat_map(|s| s.keys()).map(|s| s.as_str())
    }
}

pub(super) fn scan(a: &Assets) -> Found {
    let packs = packs::all(a);
    let place = |rel: &str| a.packs.path(rel).unwrap_or_else(|_| a.game.join(rel));
    let mut all = All::new();
    let mut add = |kind: AssetKind, name: &str, file: PathBuf, stamp: Option<u64>| {
        let m = std::fs::metadata(&file).ok();
        let bytes = m.as_ref().map_or(0, |m| m.len());
        let time = m.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let (pack, inside) = packs::owner(a, &file).unzip();
        let own = pack.is_none() && file.starts_with(&a.game);
        let stamp = stamp.unwrap_or_else(|| hash(&(bytes, time.map(|t| t.as_micros()))));
        let path = file.strip_prefix(&a.game).ok().filter(|_| Workspace::is_source(&a.game, &file));
        let path = inside.or_else(|| Some(path?.to_str()?.replace('\\', "/")));
        let path = path.filter(|_| kind != AssetKind::Material);
        let e = Entry { asset: Asset { kind, name: name.into() }, file, bytes, stamp, own, path, pack };
        all.entry(kind).or_default().entry(name.into()).or_insert(e);
    };
    let shared = [a.cook.art.as_path(), a.cook.made.as_path()];
    for dir in std::iter::once(a.cook.game.as_path()).chain(a.packs.dirs()).chain(shared) {
        for (kind, sub, end) in [
            (AssetKind::Model, "models", ".skraw"),
            (AssetKind::Texture, "textures", "_base.png"),
            (AssetKind::Sky, "skies", ".hdr"),
        ] {
            let home = dir.join(sub);
            let all = if kind == AssetKind::Model { skald_core::files::walk(&home) } else { list(&home) };
            for p in all {
                let name = p.strip_prefix(&home).ok().and_then(|n| n.to_str()?.strip_suffix(end));
                if let Some(n) = name.filter(|n| !n.starts_with("editor_studio")) {
                    add(kind, &n.replace('\\', "/"), p.clone(), None);
                }
            }
        }
    }
    for dir in a.sounds().iter().take(2 + packs.len()) {
        for p in list(dir) {
            let sound = p.extension().is_some_and(|x| ["wav", "ogg", "flac", "mp3"].iter().any(|e| x == *e));
            if let Some(n) = p.file_stem().and_then(|n| n.to_str()).filter(|_| sound) {
                add(AssetKind::Sound, n, p.clone(), None);
            }
        }
    }
    for (kind, dir) in
        [(AssetKind::Prefab, "prefabs"), (AssetKind::Character, "characters"), (AssetKind::Effect, "effects")]
    {
        for n in a.list(dir, "toml") {
            add(kind, &n, place(&format!("{dir}/{n}.toml")), None);
        }
    }
    for n in packs.iter().flat_map(Pack::prefabs) {
        add(AssetKind::Prefab, &n, place(&format!("prefabs/{n}.toml")), None);
    }
    for f in a.below("prefabs", "toml").iter().filter(|f| f.matches('/').count() > 1) {
        if let Some(n) = f.strip_prefix("prefabs/").and_then(|n| n.strip_suffix(".toml")) {
            add(AssetKind::Prefab, n, a.game.join(f), None);
        }
    }
    for (n, s) in super::sprites::all(a) {
        add(AssetKind::Sprite, &n, a.game.join(s.file), Some(hash(&s.stamp)));
    }
    for (n, text) in skald_core::effects::built_in_texts() {
        add(AssetKind::Effect, *n, format!("effects/{n}.toml").into(), Some(hash(text)));
    }
    let own = std::iter::once("materials.toml".to_string()).chain(a.below("materials", "toml"));
    let own = own.filter_map(|f| Some((place(&f), a.toml::<toml::Table>(&f).ok()?)));
    let read = |f: PathBuf| {
        let t = std::fs::read_to_string(&f).ok()?.parse::<toml::Table>().ok()?;
        Some((f, t))
    };
    for (f, t) in own.chain(a.packs.dirs().filter_map(|d| read(d.join("materials.toml")))) {
        for (n, v) in t.iter().filter(|(n, _)| !n.starts_with("editor_studio")) {
            add(AssetKind::Material, n, f.clone(), Some(hash(&v.to_string())));
        }
    }
    Found { all, packs }
}
fn list(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().filter_map(|e| Some(e.ok()?.path())).collect()
}
fn hash(v: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}
