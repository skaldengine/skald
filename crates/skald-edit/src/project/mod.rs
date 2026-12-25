//! Geöffnete Dateien eines Spiels und alles, was man mit ihnen tun kann.
mod address;
mod attempt;
mod carry;
mod difference;
mod disk;
mod divide;
mod driver;
mod edit;
mod file;
mod gather;
mod history;
mod index;
mod link;
mod merge;
mod named;
mod objects;
mod parts;
mod prefab;
mod query;
mod recover;
mod review;
mod rows;
mod structure;

pub use carry::Spot;
pub use disk::{Conflict, Refresh, Saved, write};
pub use divide::{LONG, Split};
pub use driver::{Merged, merge_texts};
pub use history::Changes;
pub use named::{Named, Use, Uses};
pub(crate) use objects::{Aim, Moved, New, Twins};
pub use objects::{ObjectValues, Objects, WorldPlace};
pub use query::{Info, Sort};
pub use review::{Foreign, KeyChange};

use crate::{ThingId, text::Block};
use anyhow::{Context, Result, ensure};
use file::File;
use history::History;
use skald_core::{files::within, scene::object::Components};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Alle geöffneten Dateien eines Spiels. Pfade gelten ab dem Spielordner und benutzen `/`: `scenes/valley/rocks.toml`.
pub struct Project {
    game: PathBuf,
    files: BTreeMap<String, File>,
    /// Geöffnete Szenen, damit neue Dateien in ihrem Ordner auffallen
    scenes: Vec<String>,
    history: History,
    next: u32,
    revision: u64,
    /// Stand, aus dem die laufende Welt entstand
    shown: link::Shown,
    conflicts: Vec<Conflict>,
    index: index::Index,
    held: objects::Held,
    pub components: Components,
}

impl Project {
    /// `game` ist der Ordner des Spiels, `mygame`. Gelesen wird noch nichts.
    pub fn new(game: impl AsRef<Path>) -> Self {
        Self {
            game: game.as_ref().into(),
            files: BTreeMap::new(),
            scenes: vec![],
            history: History::default(),
            next: 1,
            revision: 0,
            shown: Default::default(),
            conflicts: vec![],
            index: Default::default(),
            held: Default::default(),
            components: Components::engine(),
        }
    }
    pub fn game(&self) -> &Path {
        &self.game
    }
    /// Alle Dateien einer Szene öffnen, dazu die Prefabs, die sie benutzt. Schon Geöffnetes bleibt, wie es ist.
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
    /// Eine einzelne Datei öffnen: `materials.toml`, `characters/held.toml`, `prefabs/house.toml`, …
    pub fn open(&mut self, file: &str) -> Result<()> {
        if let Some(f) = self.files.get(file) {
            if !f.is_gone() {
                return Ok(());
            }
            let back = f.disk.is_none() && !self.is_open() && self.game.join(file).exists();
            ensure!(back, "{file} is deleted, the next save removes it");
            // Hier gelöscht, und danach hat sie jemand neu angelegt
            self.refresh()?;
            ensure!(self.files.get(file).is_some_and(|f| !f.is_gone()), "{file} cannot be read");
            return Ok(());
        }
        let path = within(&self.game, file)?;
        let text = std::fs::read_to_string(&path).with_context(|| format!("{} is missing", path.display()))?;
        let f = File::read(file, &text, || fresh(&mut self.next)).with_context(|| format!("error in {file}"))?;
        self.files.insert(file.into(), f);
        Ok(())
    }
    /// Alle Dateien eines Ordners öffnen, z. B. `materials`. Rückgabe: ihre Pfade
    pub fn open_folder(&mut self, dir: &str) -> Result<Vec<String>> {
        let all = self.below(dir);
        all.iter().try_for_each(|f| self.open(f))?;
        Ok(all)
    }
    /// Neue, leere Datei. Auf der Platte entsteht sie beim Speichern.
    pub fn create(&mut self, file: &str) -> Result<()> {
        let known = [".toml", ".talk", ".luau", ".slang"].iter().any(|e| file.ends_with(e));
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
    /// Öffnen, oder anlegen, wenn es sie nicht gibt
    pub fn open_or_create(&mut self, file: &str) -> Result<()> {
        let gone = self.files.get(file).map_or_else(|| !self.game.join(file).exists(), |f| f.is_gone());
        if gone { self.create(file) } else { self.open(file) }
    }
    /// Steigt mit jeder Änderung
    pub fn revision(&self) -> u64 {
        self.revision
    }
    /// Prefabs öffnen, die in geöffneten Dateien vorkommen, auch verschachtelte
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
    /// Alle `.toml` unter einem Ordner, in der Reihenfolge der Engine, ohne die, die beim Speichern verschwinden
    fn below(&self, dir: &str) -> Vec<String> {
        let all = skald_core::files::walk(self.game.join(dir)).into_iter();
        let mut v: Vec<String> = all
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .filter_map(|p| Some(p.strip_prefix(&self.game).ok()?.to_str()?.replace('\\', "/")))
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
