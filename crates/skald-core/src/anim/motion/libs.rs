//! Bibliotheken aufgenommener Bewegungen finden und einmal laden: `motions/<name>.skmo` im Spiel oder in `cache/art`.
use super::BoneClip;
use crate::{assets::Cooker, files};
use anyhow::{Context, Result, ensure};
use skald_asset::motion::Library;
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

type Open = Arc<Mutex<HashMap<String, Arc<Library>>>>;

#[derive(Clone, Default)]
pub struct Libs {
    dirs: Vec<PathBuf>,
    /// Wohin fertige Suchtabellen gehören
    pub cooked: PathBuf,
    open: Open,
}
impl Libs {
    pub fn new(cook: &Cooker, game: &Path) -> Self {
        let name = game.file_name().unwrap_or_default();
        let own = Some(game.join("motions")).filter(|d| files::stays(game, d));
        Self {
            dirs: own.into_iter().chain([cook.art.join("motions")]).collect(),
            cooked: cook.cooked.join(name).join("moves"),
            open: Open::default(),
        }
    }
    pub fn file(&self, n: &str) -> Option<PathBuf> {
        let all = self.dirs.iter().filter_map(|d| files::within(d, &format!("{n}.skmo")).ok());
        all.into_iter().find(|p| files::exists(p))
    }
    /// Namen aller Bibliotheken
    pub fn names(&self) -> Vec<String> {
        let all = self.dirs.iter().flat_map(files::list).filter(|p| p.extension().is_some_and(|e| e == "skmo"));
        let all: BTreeMap<String, ()> = all.filter_map(|p| Some((p.file_stem()?.to_str()?.into(), ()))).collect();
        all.into_keys().collect()
    }
    pub fn get(&self, n: &str) -> Result<Arc<Library>> {
        if let Some(l) = self.open.lock().unwrap().get(n) {
            return Ok(l.clone());
        }
        files::check_name(n)?;
        let f = self.file(n).with_context(|| {
            format!("motions/{n}.skmo is missing. Available: {:?}. Create it with: skald import", self.names())
        })?;
        let l = Arc::new(Library::load(&f)?);
        self.open.lock().unwrap().insert(n.into(), l.clone());
        Ok(l)
    }
    /// Nach einer Änderung auf der Platte alles neu lesen
    pub fn forget(&self) {
        self.open.lock().unwrap().clear();
    }
    /// `bibliothek/name`
    pub fn clip(&self, n: &str) -> Result<BoneClip> {
        let (lib, take) =
            n.split_once('/').with_context(|| format!("motion = \"{n}\": write it as \"library/name\""))?;
        let l = self.get(lib)?;
        Ok(BoneClip::new(l.take(take).with_context(|| format!("motions/{lib}.skmo"))?, l.skeleton.clone()))
    }
    /// Alle Aufnahmen, auf die ein Muster passt. `*` steht am Ende für beliebige Zeichen: `held/run*`
    pub fn all(&self, pattern: &str) -> Result<Vec<BoneClip>> {
        let Some(start) = pattern.strip_suffix('*') else { return Ok(vec![self.clip(pattern)?]) };
        let (lib, start) =
            start.split_once('/').with_context(|| format!("\"{pattern}\": write it as \"library/name\""))?;
        let l = self.get(lib)?;
        let hit: Vec<BoneClip> = l
            .takes
            .iter()
            .filter(|t| t.0.starts_with(start))
            .map(|t| BoneClip::new(t.1.clone(), l.skeleton.clone()))
            .collect();
        ensure!(
            !hit.is_empty(),
            "\"{pattern}\" matches no motion. Available: {:?}",
            l.takes.keys().collect::<Vec<_>>()
        );
        Ok(hit)
    }
}
