pub mod menu;
mod named;
mod plan;

use super::{
    Shell, Win,
    dock::{self, Pane},
};
use crate::{files, toast::Tone};
use egui_tiles::{Tile, Tiles, Tree};
pub use named::Owner;
use named::{Ref, Shelf, Stored};
use plan::{DEFAULT, SMALL};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, time::Duration};

pub const NARROW: f32 = 1500.0;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Place {
    pub title: String,
    pub pos: Option<[i32; 2]>,
    pub size: [u32; 2],
    pub maximized: bool,
}
impl Default for Place {
    fn default() -> Self {
        Self { title: String::new(), pos: None, size: [900, 700], maximized: false }
    }
}

impl Shell {
    fn layout_file(&self) -> PathBuf {
        self.ed.root.join("cache/editor/windows.json")
    }
    fn shelf(&self) -> Shelf {
        Shelf::new(&self.ed.root, &self.ed.game)
    }
    pub(super) fn load_layout(&mut self) -> Vec<Win> {
        if self.fixed {
            (self.ed.prefs.layout, self.ed.prefs.layout_free) = (DEFAULT.into(), true);
        }
        let all: Vec<Stored> = if self.fixed { vec![] } else { files::read_json(&self.layout_file()) };
        let known: Vec<Stored> = all.into_iter().filter_map(named::tidy).collect();
        if !known.is_empty() {
            return known.into_iter().map(|s| Win::new(s.tree, s.place)).collect();
        }
        if !self.fixed {
            self.ed.show.push("start".into());
        }
        self.ed.prefs.layout = DEFAULT.into();
        let place = Place { size: [1920, 1080], maximized: true, ..Default::default() };
        named::usual().into_iter().map(|s| Win::new(s.tree, place.clone())).collect()
    }
    pub fn store(&mut self, now: bool) {
        if self.fixed || !now && self.stored.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.stored = std::time::Instant::now();
        self.ed.prefs.save();
        self.ed.look.store(&self.ed.dir());
        self.wins.iter_mut().for_each(|w| dock::store(&mut w.tree));
        let text = serde_json::to_string_pretty(&refs(&self.wins)).unwrap_or_default();
        if text != self.last {
            if let Err(e) = files::write(&self.layout_file(), text.as_bytes()) {
                log::warn!("The layout could not be saved: {e:#}");
            }
            self.last = text;
        }
    }
    pub(super) fn fit(&mut self, points: f32) {
        self.wide = points;
        let want = if points < NARROW { SMALL } else { DEFAULT };
        if self.ed.prefs.layout_free && self.ed.prefs.layout != want {
            self.arrange(want);
        }
    }
    pub(super) fn arrange(&mut self, id: &str) {
        let mut windows = match self.shelf().load(id) {
            Ok(w) => w,
            Err(e) => return self.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        };
        if self.wide > 0.0 && plan::find(id).is_some() {
            windows.iter_mut().for_each(|w| plan::widen(&mut w.tree, self.wide));
        }
        let mut old: HashMap<String, Pane> = HashMap::new();
        for w in &mut self.wins {
            for id in ids(&w.tree) {
                old.extend(dock::take(&mut w.tree, &id).map(|p| (id, p)));
            }
            w.full = None;
        }
        self.wins.truncate(windows.len());
        for (nr, mut new) in windows.into_iter().enumerate() {
            dock::adopt(&mut new.tree, &mut old);
            match self.wins.get_mut(nr) {
                Some(w) => w.tree = new.tree,
                None => self.wins.push(Win::new(new.tree, new.place)),
            }
        }
        self.ed.prefs.layout = id.into();
    }
    pub(super) fn keep_as(&mut self, owner: Owner, title: &str) {
        self.wins.iter_mut().for_each(|w| dock::store(&mut w.tree));
        match self.shelf().save(owner, title, refs(&self.wins)) {
            Ok(id) => {
                (self.ed.prefs.layout, self.ed.prefs.layout_free) = (id, false);
                self.ed.toasts.add(Tone::Good, format!("The layout '{}' is saved", title.trim()));
            }
            Err(e) => self.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        }
    }
}

fn refs(wins: &[Win]) -> Vec<Ref<'_>> {
    wins.iter().map(|w| Ref { place: &w.place, tree: &w.tree }).collect()
}
pub fn ids(t: &Tree<Pane>) -> Vec<String> {
    t.tiles.tiles().filter_map(|t| if let Tile::Pane(p) = t { Some(p.id.clone()) } else { None }).collect()
}
pub fn lone(name: &str, p: Pane) -> Tree<Pane> {
    let mut t = Tiles::default();
    let p = t.insert_pane(p);
    let root = t.insert_tab_tile(vec![p]);
    Tree::new(egui::Id::unique(name), root, t)
}

#[cfg(test)]
pub fn usual() -> Tree<Pane> {
    plan::tree(&plan::ALL[0].plan, "test")
}
