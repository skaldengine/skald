//! Anordnung der Fenster und Bereiche: laden, speichern, wiederherstellen. Steht in cache/editor/layout.json
use super::{
    Shell, Win,
    dock::{self, Pane},
};
use crate::{files, panel};
use egui_tiles::{Tile, Tiles, Tree};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, time::Duration};

/// Lage eines Fensters auf dem Bildschirm, in Pixeln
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
#[derive(Serialize, Deserialize)]
struct Stored {
    place: Place,
    tree: Tree<Pane>,
}
#[derive(Serialize)]
struct Ref<'a> {
    place: &'a Place,
    tree: &'a Tree<Pane>,
}

impl Shell {
    fn layout_file(&self) -> PathBuf {
        self.ed.root.join("cache/editor/layout.json")
    }
    pub(super) fn load_layout(&mut self) -> Vec<Win> {
        let all: Vec<Stored> = if self.fixed { vec![] } else { files::read_json(&self.layout_file()) };
        let known = |s: &Stored| ids(&s.tree).iter().all(|i| panel::find(i).is_some());
        if !all.is_empty() && all.iter().all(known) {
            return all.into_iter().map(|s| Win::new(s.tree, s.place)).collect();
        }
        // Zum ersten Mal hier: mit der Startseite beginnen
        if !self.fixed {
            self.ed.show.push("start".into());
        }
        let place = Place { size: [1920, 1080], maximized: true, ..Default::default() };
        vec![Win::new(dock::standard("main"), place)]
    }
    /// Höchstens alle zwei Sekunden und nur, wenn sich etwas geändert hat. `now`: sofort
    pub fn store(&mut self, now: bool) {
        if self.fixed || !now && self.stored.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.stored = std::time::Instant::now();
        self.ed.prefs.save();
        self.ed.look.store(&self.ed.dir());
        self.wins.iter_mut().for_each(|w| dock::store(&mut w.tree));
        let all: Vec<_> = self.wins.iter().map(|w| Ref { place: &w.place, tree: &w.tree }).collect();
        let text = serde_json::to_string_pretty(&all).unwrap_or_default();
        if text != self.last {
            if let Err(e) = files::write(&self.layout_file(), text.as_bytes()) {
                log::warn!("The layout could not be saved: {e:#}");
            }
            self.last = text;
        }
    }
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
