//! Zuletzt benutzte Projekte: eine Liste für alle Ordner dieses Benutzers, nicht für ein Spiel.
use crate::{files, pictures};
use serde::{Deserialize, Serialize};
use skald_files::{Workspace, is_game, personal};
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Mehr merkt sich die Liste nicht
const MOST: usize = 30;

/// Wo sich der Editor die Liste merkt und wohin neue Projekte kommen
#[derive(Clone, Debug)]
pub struct Shelf {
    notes: PathBuf,
    pub projects: PathBuf,
}
impl Default for Shelf {
    fn default() -> Self {
        Self { notes: personal::notes(), projects: personal::projects() }
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Seen {
    path: PathBuf,
    /// Sekunden seit 1970
    opened: u64,
}
/// Ein Projekt, wie es auf seiner Karte steht
#[derive(Clone, Debug)]
pub struct Known {
    pub path: PathBuf,
    pub title: String,
    pub picture: Option<PathBuf>,
    /// Vor so vielen Sekunden zuletzt geöffnet
    pub ago: u64,
    /// Der Ordner ist noch da
    pub here: bool,
}
impl Shelf {
    /// Alles in einem Ordner, damit Skripte und Tests die Liste des Benutzers in Ruhe lassen
    pub fn apart(dir: &Path) -> Self {
        Self { notes: dir.join("notes"), projects: dir.join("projects") }
    }
    fn file(&self) -> PathBuf {
        self.notes.join("projects.json")
    }
    fn read(&self) -> Vec<Seen> {
        files::read_json(&self.file())
    }
    fn write(&self, v: &[Seen]) {
        if let Err(e) = files::write_json(&self.file(), &v) {
            log::warn!("The list of projects could not be saved: {e:#}");
        }
    }
    /// Dieses Projekt ist gerade offen
    pub fn remember(&self, game: &Path) {
        let mut v = self.read();
        v.retain(|s| s.path != game);
        v.insert(0, Seen { path: game.into(), opened: now() });
        v.truncate(MOST);
        self.write(&v);
    }
    /// Von der Liste nehmen. Der Ordner bleibt, wie er ist
    pub fn forget(&self, game: &Path) {
        let mut v = self.read();
        v.retain(|s| s.path != game);
        self.write(&v);
    }
    /// Alle von der Liste nehmen, die es nicht mehr gibt
    pub fn tidy(&self) {
        let mut v = self.read();
        v.retain(|s| is_game(&s.path));
        self.write(&v);
    }
    /// Nur die Ordner, das neueste zuerst
    pub fn paths(&self) -> Vec<PathBuf> {
        self.read().into_iter().map(|s| s.path).collect()
    }
    /// Alles für die Karten, das neueste zuerst
    pub fn known(&self) -> Vec<Known> {
        let t = now();
        let one = |s: Seen| Known {
            title: title(&s.path),
            picture: picture(&s.path),
            ago: t.saturating_sub(s.opened),
            here: is_game(&s.path),
            path: s.path,
        };
        self.read().into_iter().map(one).collect()
    }
}
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
fn table(p: &Path) -> Option<toml::Table> {
    std::fs::read_to_string(p).ok()?.parse().ok()
}
/// Titel aus der `game.toml`, sonst der Name des Ordners
pub fn title(game: &Path) -> String {
    let own = table(&game.join("game.toml")).and_then(|t| Some(t.get("title")?.as_str()?.to_string()));
    own.unwrap_or_else(|| game.file_name().map_or_else(|| "?".into(), |n| n.to_string_lossy().into_owned()))
}
/// Das neueste Bild, das der Editor von einer Szene gemacht hat, sonst das erste Prüfbild
fn picture(game: &Path) -> Option<PathBuf> {
    let (root, name) = Workspace::of("", game);
    let own = std::fs::read_dir(root.join("cache/editor").join(name).join("scenes")).into_iter().flatten().flatten();
    let own = own.map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "png"));
    own.max_by_key(|p| pictures::written(p)).or_else(|| {
        let t = table(&game.join("pictures.toml"))?;
        let all = t.get("picture")?.as_array()?.iter().filter_map(|p| p.get("name")?.as_str());
        all.map(|n| game.join("pictures").join(format!("{n}.png"))).find(|p| p.is_file())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projects_are_remembered_and_forgotten() {
        let d = std::env::temp_dir().join(format!("skald-recent-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let (s, a, b) = (Shelf::apart(&d), d.join("a"), d.join("b"));
        for g in [&a, &b] {
            std::fs::create_dir_all(g).unwrap();
            std::fs::write(g.join("game.toml"), "title = \"The game\"").unwrap();
            s.remember(g);
        }
        s.remember(&a);
        assert_eq!(s.paths(), [a.clone(), b.clone()]);
        std::fs::remove_dir_all(&b).unwrap();
        let k = s.known();
        assert_eq!((k[0].title.as_str(), k[0].here, k[1].title.as_str(), k[1].here), ("The game", true, "b", false));
        s.tidy();
        assert_eq!(s.paths(), [a.clone()]);
        s.forget(&a);
        assert!(s.paths().is_empty());
        std::fs::remove_dir_all(d).ok();
    }
}
