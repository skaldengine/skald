mod alone;
mod girth;
mod known;
mod lamp;
mod mesh;
mod outlook;
mod shards;
mod speech;
mod start;
mod texture;
mod track;
mod weave;

pub(super) use outlook::outlook_name;
pub use outlook::{OutlookInfo, is_outlook};
pub(super) use shards::whole;
pub use shards::{ShardNames, shard_name};
pub(super) use weave::fabrics;

pub use speech::{Take, voice_name};
pub use start::Start;

use crate::files;
use crate::files::Workspace;
use anyhow::Result;
use skald_asset::make;
use skald_packages::Packages;
use skald_ui::{Folder, Unsaved};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::UNIX_EPOCH,
};

#[derive(Clone)]
pub struct Cooker {
    pub game: PathBuf,
    pub art: PathBuf,
    pub basic: PathBuf,
    pub made: PathBuf,
    pub cooked: PathBuf,
    own: PathBuf,
    kept: PathBuf,
    marked: Arc<Mutex<mesh::Marked>>,
    begun: Arc<Mutex<BTreeMap<String, Arc<texture::Turn>>>>,
    known: Arc<known::Known>,
    start: start::Slot,
    packs: Packages,
    unsaved: Unsaved,
}

pub(crate) fn stamp(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    Some(format!("{}-{}", m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_micros()))
}

impl Cooker {
    pub(super) fn new(root: &Workspace, game: &str, folder: &Folder) -> Self {
        let cooked = root.join("cache/cooked");
        let own = cooked.join(game.trim_start_matches("../"));
        let id = folder.info.clone().own(game);
        let user = || files::personal::user_dir(&id).unwrap_or_else(|| std::env::temp_dir().join(&id));
        Self {
            game: folder.game.clone(),
            art: root.join("cache/art"),
            basic: root.engine("assets"),
            made: root.join("cache/basis"),
            kept: if files::finished() { user().join("cache") } else { own.clone() },
            own,
            cooked,
            marked: Default::default(),
            begun: Default::default(),
            known: Default::default(),
            start: Default::default(),
            packs: folder.packs.clone(),
            unsaved: folder.unsaved.clone(),
        }
    }
    pub(super) fn repack(&mut self, packs: Packages) {
        self.packs = packs;
    }
    pub(crate) fn raw_or_cooked(&self, n: &str) -> PathBuf {
        Some(self.source(n)).filter(|p| files::exists(p)).unwrap_or_else(|| files::place(&self.cooked, n))
    }
    fn fresh(&self, out: &Path, key: &str) -> bool {
        out.exists() && std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| k == key)
    }
    fn done(&self, out: &Path, key: &str) -> Result<()> {
        self.replace(&out.with_extension("key"), key.as_bytes())
    }
    fn replace(&self, out: &Path, b: &[u8]) -> Result<()> {
        let tmp = files::beside(out);
        std::fs::create_dir_all(out.parent().unwrap())?;
        std::fs::write(&tmp, b)?;
        Ok(std::fs::rename(tmp, out)?)
    }

    pub fn source(&self, rel: &str) -> PathBuf {
        let rest = [&self.art, &self.basic, &self.made].map(|d| files::place(d, rel));
        let found = self.packs.raw(rel).or_else(|| rest.into_iter().find(|p| files::exists(p)));
        found.unwrap_or_else(|| files::place(&self.art, rel))
    }
    fn target(&self, src: &Path) -> PathBuf {
        if let Some(p) = self.packs.list.iter().find(|p| src.starts_with(&p.dir)) {
            return self.cooked.join(format!("package_{}_{}", p.info.name, p.info.version));
        }
        if src.starts_with(&self.game) { self.own.clone() } else { self.cooked.clone() }
    }
    pub fn mesh_files(&self, name: &str) -> (PathBuf, PathBuf) {
        if is_outlook(name) {
            return (self.outlook_file(name, "skraw"), self.outlook_file(name, "skm"));
        }
        let rel = format!("models/{}.skraw", shards::whole(name).unwrap_or(name));
        let out = |raw: &Path| files::place(&self.target(raw), &format!("{name}.skm"));
        if self.starting().is_some_and(|s| s.has_no_raw(name)) {
            let raw = files::place(&self.art, &rel);
            let out = out(&raw);
            if files::exists(&out) {
                return (raw, out);
            }
        }
        let raw = self.source(&rel);
        let raw = if raw.is_file() { raw } else { self.track_file(name).unwrap_or(raw) };
        let out = out(&raw);
        (raw, out)
    }
    pub(in crate::assets) fn deeper(&self, name: &str) -> String {
        let dirs = [&self.game, &self.art].into_iter().map(PathBuf::as_path).chain(self.packs.dirs());
        let below = |d: &Path| {
            let d = d.join("models");
            let name = |f: PathBuf| Some(f.strip_prefix(&d).ok()?.to_str()?.strip_suffix(".skraw")?.replace('\\', "/"));
            files::walk(&d).into_iter().filter_map(name).collect::<Vec<_>>()
        };
        let all: Vec<String> = dirs.flat_map(below).collect();
        let other = skald_ui::likely(name, all.iter().map(String::as_str));
        other.map_or_else(String::new, |o| format!(". The name of a model is its path below models/, write {o}"))
    }
    pub fn set_files(&self, name: &str) -> (PathBuf, [PathBuf; 3]) {
        if is_outlook(name) {
            let out = ["0.skt", "1.skt", "2.skt"].map(|k| self.outlook_file(name, k));
            return (out[0].parent().unwrap().into(), out);
        }
        let base = self.source(&format!("textures/{name}_base.png"));
        let out = self.target(&base);
        (base.parent().unwrap().into(), [0, 1, 2].map(|i| files::place(&out, &format!("{name}.{i}.skt"))))
    }
    pub fn nav_files(&self, scene: &str) -> [PathBuf; 2] {
        [&self.kept, &self.cooked].map(|d| files::place(d, &format!("nav_{scene}.nav")))
    }
    pub fn land_dirs(&self) -> [PathBuf; 2] {
        [self.kept.clone(), self.cooked.clone()]
    }
    pub fn has_mesh(&self, name: &str) -> bool {
        let (a, b) = self.mesh_files(name);
        files::exists(a) || files::exists(b)
    }
    pub fn has_set(&self, name: &str) -> bool {
        let (a, b) = self.set_files(name);
        let raw = files::place(&a, &format!("{name}_base.png"));
        files::exists(raw) || files::exists(&b[0]) || make::BASIC.contains(&name)
    }
}
