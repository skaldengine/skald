mod address;
mod attempt;
mod brought;
mod carry;
mod difference;
mod disk;
mod divide;
mod driver;
mod edit;
mod file;
mod files;
mod gather;
mod history;
mod index;
mod link;
mod merge;
mod named;
mod objects;
mod others;
mod parts;
mod prefab;
mod query;
mod recover;
mod review;
mod rows;
mod screens;
mod structure;
mod tables;
mod taken;
mod trial;

pub use carry::Spot;
pub use disk::{Conflict, Refresh, Saved, write};
pub use divide::{LONG, Split};
pub use driver::{Merged, merge_texts};
pub use files::{Guess, Place, Plan, SHELVES, Shelf, What};
pub use history::{Changes, Left, Over, Turned, Voice, clash, left_alone};
pub use link::Seen;
pub use named::{Named, Use, Uses, scene_texts};
pub(crate) use objects::{Aim, Chance, Moved, New, Order, Twins};
pub use objects::{ObjectValues, Objects, Standing, WorldPlace, shape_values};
pub(crate) use others::PIECES;
pub use others::{Set, View};
pub use query::{Info, Sort};
pub(crate) use review::between;
pub use review::{Foreign, KeyChange};
pub use taken::Before;
pub use trial::{PlayChange, PlayWhat, Played, Spread};

use crate::{ThingId, text::Block};
use anyhow::{Context, Result, ensure};
use file::File;
use history::History;
use skald_core::{files::within, scene::object::Components};
use skald_packages::Packages;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Project {
    game: PathBuf,
    files: BTreeMap<String, File>,
    scenes: Vec<String>,
    history: History,
    next: u32,
    revision: u64,
    shown: link::Shown,
    pretended: Option<Seen>,
    conflicts: Vec<Conflict>,
    index: index::Index,
    trial: Option<trial::Trial>,
    held: objects::Held,
    pub components: Components,
    pub packs: Packages,
    pub sizes: BTreeMap<String, [[f64; 3]; 2]>,
    pub trash: PathBuf,
}

impl Project {
    pub fn new(game: impl AsRef<Path>) -> Self {
        Self {
            game: game.as_ref().into(),
            files: BTreeMap::new(),
            scenes: vec![],
            history: History::default(),
            next: 1,
            revision: 0,
            shown: Default::default(),
            pretended: None,
            conflicts: vec![],
            index: Default::default(),
            trial: None,
            held: Default::default(),
            components: Components::engine(),
            packs: Packages::default(),
            sizes: BTreeMap::new(),
            trash: game.as_ref().join("cache/trash"),
        }
    }
    pub fn game(&self) -> &Path {
        &self.game
    }
    pub fn open_scene(&mut self, name: &str) -> Result<()> {
        let main = format!("scenes/{name}.toml");
        self.open(&main)?;
        for f in self.below(&format!("scenes/{name}")) {
            self.open(&f)?;
        }
        if !self.scenes.iter().any(|s| s == name) {
            self.scenes.push(name.into());
        }
        self.open_prefabs()
    }
    pub fn open(&mut self, file: &str) -> Result<()> {
        if let Some(f) = self.files.get(file) {
            if !f.is_gone() {
                return Ok(());
            }
            let back = f.disk.is_none() && !self.is_open() && self.game.join(file).exists();
            ensure!(back, "{file} is deleted, the next save removes it");
            self.refresh()?;
            ensure!(self.files.get(file).is_some_and(|f| !f.is_gone()), "{file} cannot be read");
            return Ok(());
        }
        let path = self.brought(file).map_or_else(|| within(&self.game, file), Ok)?;
        let text = std::fs::read_to_string(&path).map_err(|e| {
            let what = if e.kind() == std::io::ErrorKind::NotFound { "is missing" } else { "cannot be read" };
            anyhow::Error::from(e).context(format!("{} {what}", path.display()))
        })?;
        let f = File::read(file, &text, || fresh(&mut self.next)).with_context(|| format!("error in {file}"))?;
        if let Some(t) = &mut self.trial {
            t.opened(file, &f);
        }
        self.files.insert(file.into(), f);
        Ok(())
    }
    pub fn open_folder(&mut self, dir: &str) -> Result<Vec<String>> {
        let all = self.below(dir);
        all.iter().try_for_each(|f| self.open(f))?;
        Ok(all)
    }
    pub fn create(&mut self, file: &str) -> Result<()> {
        let known = [".toml", ".talk", ".luau", ".slang", ".lock"].iter().any(|e| file.ends_with(e));
        ensure!(known && !file.contains(['\\', ':']), "'{file}' has to be a path like scenes/x/rocks.toml");
        ensure!(!file.split('/').any(|p| p.is_empty() || p == ".."), "'{file}' has to stay inside the game folder");
        within(&self.game, file)?;
        let old = self.files.get(file);
        let free = old.map_or_else(|| !self.game.join(file).exists(), |f| f.is_gone());
        ensure!(free, "{file} already exists");
        let disk = old.and_then(|f| f.disk.clone());
        self.edit(&format!("New file {file}"), |p| {
            p.touch(file);
            let id = fresh(&mut p.next);
            p.files.insert(file.into(), File { disk, ..File::empty(file, id) });
            Ok(())
        })
    }
    pub fn open_or_create(&mut self, file: &str) -> Result<()> {
        let gone = self.files.get(file).map_or_else(|| !self.game.join(file).exists(), |f| f.is_gone());
        if gone { self.create(file) } else { self.open(file) }
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    fn open_prefabs(&mut self) -> Result<()> {
        loop {
            let used = self.used_prefabs();
            let new: Vec<_> = used.into_iter().filter(|f| !self.files.contains_key(f)).collect();
            let new: Vec<_> = new.into_iter().filter(|f| within(&self.game, f).is_ok_and(|p| p.exists())).collect();
            if new.is_empty() {
                return Ok(());
            }
            new.iter().try_for_each(|f| self.open(f))?;
        }
    }
    fn used_prefabs(&self) -> Vec<String> {
        let all = self.files.values().flat_map(|f| f.blocks.iter()).filter(|b| b.may_copy());
        all.filter_map(|b| Some(format!("prefabs/{}.toml", b.values().get("prefab")?.as_str()?))).collect()
    }
    fn below(&self, dir: &str) -> Vec<String> {
        let home = self.place(dir);
        let all = skald_core::files::walk(&home).into_iter();
        let mut v: Vec<String> = all
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .filter_map(|p| Some(format!("{dir}/{}", p.strip_prefix(&home).ok()?.to_str()?.replace('\\', "/"))))
            .filter(|f: &String| self.files.get(f).is_none_or(|f| !f.is_gone()))
            .collect();
        v.sort();
        v
    }
    fn block(&self, id: ThingId) -> Option<&Arc<Block>> {
        let (f, i) = self.at(id)?;
        self.files[f].blocks.get(i)
    }
    fn need(&self, id: ThingId) -> Result<(String, usize)> {
        self.at(id).map(|(f, i)| (f.to_string(), i)).with_context(|| format!("thing {} does not exist any more", id.0))
    }
}
fn fresh(next: &mut u32) -> ThingId {
    *next += 1;
    ThingId(*next - 1)
}
