//! Die zwei Orte, mit denen die Engine arbeitet. `home`: ihre eigenen Dateien, nur zum Lesen. `dir`: der Ordner des
//! Benutzers mit seinen Spielen und allem, was dabei entsteht. Wer einen davon braucht, bekommt ihn von hier und rät
//! nicht selbst.
use crate::exists;
use std::{
    collections::BTreeSet,
    ops::Deref,
    path::{Path, PathBuf},
};

/// Liegt diese Datei in einem Ordner, teilen sich die Spiele darunter Cache, Pakete und Vorrat.
pub const MARK: &str = "skald.toml";
/// In diesen Ordnern stehen die Spiele eines Arbeitsordners
const SHELVES: [&str; 3] = ["games", "examples", "tests"];

/// Wie ein Pfad benutzbar: `root.join("cache/dev")` liegt immer beim Benutzer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    /// Dateien der Engine: `shaders/`, `assets/`, `tools/`
    pub home: PathBuf,
    /// Ordner des Benutzers. Hier entstehen `cache/` und `dist/`
    pub dir: PathBuf,
    /// Das Spiel, das `dir` selbst ist. `None`: Ordner mit mehreren Spielen
    own: Option<String>,
}

impl Deref for Workspace {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.dir
    }
}
impl AsRef<Path> for Workspace {
    fn as_ref(&self) -> &Path {
        &self.dir
    }
}

impl Workspace {
    /// Alles an einem Ort: ein fertiges Spiel, kleine Spiele in Tests
    pub fn flat(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        Self { home: dir.clone(), dir, own: None }
    }
    /// Ein Ordner mit mehreren Spielen
    pub fn shared(home: impl Into<PathBuf>, dir: impl Into<PathBuf>) -> Self {
        Self { home: home.into(), dir: dir.into(), own: None }
    }
    /// Zu einem Spielordner sein Arbeitsordner und sein Name darin. Ohne [`MARK`] darüber gehört das Spiel sich selbst.
    pub fn of(home: impl Into<PathBuf>, game: &Path) -> (Self, String) {
        let name = game.file_name().map_or("game".into(), |n| n.to_string_lossy().into_owned());
        let shelf = game.parent().filter(|p| SHELVES.iter().any(|s| p.ends_with(s)));
        if let Some(dir) = shelf.and_then(Path::parent).filter(|d| exists(d.join(MARK))) {
            return (Self::shared(home, dir), name);
        }
        (Self { home: home.into(), dir: game.into(), own: Some(name.clone()) }, name)
    }
    /// Der nächste Ordner mit [`MARK`], von hier aus nach oben
    pub fn above(from: &Path) -> Option<&Path> {
        from.ancestors().find(|d| exists(d.join(MARK)))
    }

    /// Eine Datei der Engine
    pub fn engine(&self, rel: &str) -> PathBuf {
        self.home.join(rel)
    }
    /// Ordner eines Spiels, auch wenn es ihn noch nicht gibt
    pub fn game(&self, name: &str) -> PathBuf {
        if self.own.as_deref() == Some(name) {
            return self.dir.clone();
        }
        // Ein Spiel neben `games/`, etwa das zum Prüfen eines Pakets
        if let Some(rel) = name.strip_prefix("../") {
            return self.dir.join(rel);
        }
        let all = SHELVES.map(|s| self.dir.join(s).join(name));
        let first = &all[0];
        all.iter().find(|d| is_game(d)).unwrap_or(first).clone()
    }
    /// Namen aller Spiele
    pub fn games(&self) -> Vec<String> {
        match &self.own {
            Some(n) => vec![n.clone()],
            None => games(&self.dir),
        }
    }
    /// Steht das Spiel für sich allein?
    pub fn is_single(&self) -> bool {
        self.own.is_some()
    }
    /// Gehört dieser Pfad zum Spiel, das in `game` liegt? Bei einem einzelnen Spiel stehen Cache und fertiger Bau im
    /// selben Ordner, die Versionsverwaltung ohnehin. In `art` hat es die Programme, die seine Modelle machen.
    pub fn is_source(game: &Path, p: &Path) -> bool {
        let is_types = p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".d.luau"));
        let first = p.strip_prefix(game).ok().and_then(|r| r.components().next());
        !is_types
            && first
                .and_then(|c| c.as_os_str().to_str())
                .is_some_and(|n| !["art", "cache", "dist"].contains(&n) && !n.starts_with('.'))
    }
}

/// Liegt hier ein Spiel?
pub fn is_game(dir: &Path) -> bool {
    exists(dir.join("game.toml"))
}
/// Spiele in [`SHELVES`] unter diesem Ordner, sortiert
pub fn games(dir: &Path) -> Vec<String> {
    let all: BTreeSet<String> = SHELVES.iter().flat_map(|s| children(&dir.join(s))).collect();
    all.into_iter().collect()
}
/// Spiele direkt in diesem Ordner, sortiert
pub fn children(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    let mut v: Vec<String> =
        all.filter(|p| is_game(p)).filter_map(|p| Some(p.file_name()?.to_str()?.to_string())).collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, files: &[&str]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("skald-workspace-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        for f in files {
            std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            std::fs::write(d.join(f), "").unwrap();
        }
        d
    }
    #[test]
    fn a_game_stands_alone_unless_a_mark_is_above_it() {
        let d = folder("alone", &["games/a/game.toml"]);
        let a = d.join("games/a");
        let (w, n) = Workspace::of("engine", &a);
        assert_eq!((w.game("a"), &*w, n.as_str(), w.is_single()), (a.clone(), a.as_path(), "a", true));
        assert_eq!(w.engine("shaders"), Path::new("engine").join("shaders"));
        std::fs::write(d.join(MARK), "").unwrap();
        let (w, n) = Workspace::of("engine", &a);
        assert_eq!((w.game("a"), &*w, n.as_str(), w.is_single()), (a.clone(), d.as_path(), "a", false));
        assert_eq!(Workspace::above(&a), Some(d.as_path()));
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn games_are_found_in_all_folders() {
        let d = folder(
            "both",
            &["games/b/game.toml", "examples/a/game.toml", "tests/d/game.toml", "games/c/x.txt", "skald.toml"],
        );
        let w = Workspace::shared("engine", &d);
        assert_eq!(w.games(), ["a", "b", "d"]);
        assert_eq!(w.game("d"), d.join("tests/d"));
        assert_eq!(w.game("a"), d.join("examples/a"));
        assert_eq!(w.game("b"), d.join("games/b"));
        assert_eq!(w.game("new"), d.join("games/new"));
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn what_the_engine_makes_is_no_source() {
        let is = |p: &str| Workspace::is_source(Path::new("g"), Path::new(p));
        assert!(is("g/scenes/a.toml") && is("g/game.toml"));
        assert!(!is("g/cache/settings-g.toml") && !is("g/dist/x/y.toml") && !is("g/art/poses.toml"));
        assert!(!is("g/types/skald.d.luau") && is("g/types/own.luau"));
        assert!(!is("g/.git/x.toml") && !is("h/a.toml"));
    }
}
