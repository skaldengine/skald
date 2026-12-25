//! Was es im Spiel gibt, nach Arten sortiert. Gesucht wird auf einem Thread, die Liste davor gilt so lange weiter.
use super::{desk::Desk, thumbs::Thumbs};
use crate::asset::{Asset, AssetKind};
use skald_core::{assets::Assets, files::Workspace};
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    thread::JoinHandle,
};

/// Eine Sache aus der Bibliothek
#[derive(Clone, Debug)]
pub struct Entry {
    pub asset: Asset,
    /// Datei, aus der sie kommt
    pub file: PathBuf,
    pub bytes: u64,
    /// Ändert sich mit dem Inhalt
    pub stamp: u64,
    /// Liegt im Ordner des Spiels, nicht im gemeinsamen Vorrat `cache/art`
    pub own: bool,
    pub path: Option<String>,
}
type All = BTreeMap<AssetKind, BTreeMap<String, Entry>>;

#[derive(Default)]
pub struct Library {
    pub all: All,
    pub thumbs: Thumbs,
    pub desk: Desk,
    paths: BTreeMap<String, Asset>,
    job: Option<JoinHandle<All>>,
    stale: bool,
    /// Zählt jede neue Liste
    pub round: u64,
}
impl Library {
    pub fn new(dir: PathBuf) -> Self {
        Self { thumbs: Thumbs::new(dir), stale: true, ..Default::default() }
    }
    /// Dateien haben sich geändert
    pub fn again(&mut self) {
        self.stale = true;
        self.desk.index.again();
    }
    /// Einmal je Bild
    pub fn pump(&mut self, a: Option<&Assets>) {
        if let Some(j) = self.job.take_if(|j| j.is_finished())
            && let Ok(all) = j.join()
        {
            self.thumbs.outdated(&self.all, &all);
            let entries = all.values().flat_map(|m| m.values());
            self.paths = entries.filter_map(|e| Some((e.path.clone()?, e.asset.clone()))).collect();
            self.all = all;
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
    /// Gibt es das? Bevor die erste Liste da ist, gilt alles als vorhanden
    pub fn has(&self, k: AssetKind, n: &str) -> bool {
        self.round == 0 || self.all.get(&k).is_some_and(|s| s.contains_key(n))
    }
    pub fn names(&self, k: AssetKind) -> impl Iterator<Item = &str> {
        self.all.get(&k).into_iter().flat_map(|s| s.keys()).map(|s| s.as_str())
    }
}

fn scan(a: &Assets) -> All {
    let mut all = All::new();
    let mut add = |kind: AssetKind, name: &str, file: PathBuf, stamp: Option<u64>| {
        let m = std::fs::metadata(&file).ok();
        let bytes = m.as_ref().map_or(0, |m| m.len());
        let time = m.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let own = file.starts_with(&a.game);
        let stamp = stamp.unwrap_or_else(|| hash(&(bytes, time.map(|t| t.as_micros()))));
        let path = file.strip_prefix(&a.game).ok().filter(|_| Workspace::is_source(&a.game, &file));
        let path = path.and_then(|p| p.to_str()).filter(|_| kind != AssetKind::Material).map(|p| p.replace('\\', "/"));
        let e = Entry { asset: Asset { kind, name: name.into() }, file, bytes, stamp, own, path };
        // Das Spiel geht vor
        all.entry(kind).or_default().entry(name.into()).or_insert(e);
    };
    for dir in [&a.cook.game, &a.cook.art, &a.cook.made] {
        for (kind, sub, end) in [
            (AssetKind::Model, "models", ".skraw"),
            (AssetKind::Texture, "textures", "_base.png"),
            (AssetKind::Sky, "skies", ".hdr"),
        ] {
            for p in list(&dir.join(sub)) {
                if let Some(n) = p.file_name().and_then(|n| n.to_str()?.strip_suffix(end)) {
                    // Eigene Modelle des Editors, z. B. die Kugel für Materialien
                    if !n.starts_with("editor_studio") {
                        add(kind, n, p.clone(), None);
                    }
                }
            }
        }
    }
    for dir in a.sounds().iter().take(2) {
        for p in list(dir) {
            let sound = p.extension().is_some_and(|x| ["wav", "ogg", "flac", "mp3"].iter().any(|e| x == *e));
            if let Some(n) = p.file_stem().and_then(|n| n.to_str()).filter(|_| sound) {
                add(AssetKind::Sound, n, p.clone(), None);
            }
        }
    }
    for (kind, dir) in [(AssetKind::Prefab, "prefabs"), (AssetKind::Character, "characters")] {
        for n in a.list(dir, "toml") {
            add(kind, &n, a.game.join(dir).join(format!("{n}.toml")), None);
        }
    }
    // Prefabs dürfen auch in Ordnern liegen
    for f in a.below("prefabs", "toml").iter().filter(|f| f.matches('/').count() > 1) {
        if let Some(n) = f.strip_prefix("prefabs/").and_then(|n| n.strip_suffix(".toml")) {
            add(AssetKind::Prefab, n, a.game.join(f), None);
        }
    }
    for n in a.list("effects", "toml") {
        if let Some(at) = a.packs.raw(&format!("effects/{n}.toml")) {
            add(AssetKind::Effect, &n, at, None);
        }
    }
    for (n, s) in super::sprites::all(a) {
        add(AssetKind::Sprite, &n, a.game.join(s.file), Some(hash(&s.stamp)));
    }
    // Was die Engine mitbringt, liegt in keiner Datei
    for (n, text) in skald_core::effects::built_in_texts() {
        add(AssetKind::Effect, *n, format!("effects/{n}.toml").into(), Some(hash(text)));
    }
    for f in std::iter::once("materials.toml".to_string()).chain(a.below("materials", "toml")) {
        let Ok(t) = a.toml::<toml::Table>(&f) else { continue };
        for (n, v) in t.iter().filter(|(n, _)| !n.starts_with("editor_studio")) {
            add(AssetKind::Material, n, a.game.join(&f), Some(hash(&v.to_string())));
        }
    }
    all
}
fn list(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().filter_map(|e| Some(e.ok()?.path())).collect()
}
fn hash(v: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}
