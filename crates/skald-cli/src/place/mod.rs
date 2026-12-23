//! Um welches Spiel geht es, und wo wird gearbeitet? Entscheidet das einmal am Anfang jedes Befehls.
mod new;

pub use new::NewGame;

use anyhow::{Context, Result, bail};
use skald_core::files::{Workspace, children, games, is_game};
use std::path::{Path, PathBuf};

pub struct Place {
    pub root: Workspace,
    /// `None`: Es gibt mehrere, und keines ist genannt
    game: Option<String>,
}
impl Place {
    /// `at`: Ordner, in dem der Befehl steht. `named`: Name oder Ordner aus `--game`
    pub fn find(home: PathBuf, at: &Path, named: Option<&str>) -> Result<Self> {
        let open = |dir: &Path| {
            let (root, name) = Workspace::of(&home, dir);
            Self { root, game: Some(name) }
        };
        let inside = at.ancestors().find(|d| is_game(d));
        let shared = Workspace::above(at);
        // Steht man weder in einem Spiel noch in einem Arbeitsordner, zählt, was in diesem Ordner liegt
        let near = || {
            let own = children(at).into_iter().map(|n| at.join(n));
            own.chain(games(at).into_iter().map(|n| Workspace::shared(&home, at).game(&n))).collect::<Vec<_>>()
        };
        if let Some(n) = named {
            let dir = at.join(n);
            if is_game(&dir) {
                // Auch `.` und `..` sollen einen Namen haben
                return Ok(open(&std::fs::canonicalize(&dir).map(plain).unwrap_or(dir)));
            }
            let all: Vec<PathBuf> = match (inside, shared) {
                (_, Some(d)) => {
                    let w = Workspace::shared(&home, d);
                    w.games().iter().map(|n| w.game(n)).collect()
                }
                (Some(d), _) => vec![d.into()],
                _ => near(),
            };
            return match all.iter().find(|d| d.ends_with(n)) {
                Some(d) => Ok(open(d)),
                None => bail!("There is no game '{n}'. {}", list(&all)),
            };
        }
        if let Some(d) = inside {
            return Ok(open(d));
        }
        if let Some(d) = shared {
            let root = Workspace::shared(&home, d);
            let mut all = root.games();
            return Ok(Self { game: if all.len() == 1 { all.pop() } else { None }, root });
        }
        match &near()[..] {
            [d] => Ok(open(d)),
            [] => bail!("There is no game here. {}", list(&[])),
            all => bail!("Which game? {}", list(all)),
        }
    }
    /// Für Befehle, die zur Not ganz ohne Spiel auskommen
    pub fn or_none(home: PathBuf, at: &Path, named: Option<&str>) -> Workspace {
        Self::find(home.clone(), at, named).map_or_else(|_| Workspace::shared(home, at), |p| p.root)
    }
    /// Für Befehle, die ein bestimmtes Spiel brauchen
    pub fn game(&self) -> Result<&str> {
        let w = &self.root;
        self.game.as_deref().with_context(|| match &w.games()[..] {
            [] => format!("There is no game here. {}", list(&[])),
            all => format!("Which game? {}", list(&all.iter().map(|n| w.game(n)).collect::<Vec<_>>())),
        })
    }
}
/// Windows schreibt vor vollständige Pfade `\\?\`, damit kommen andere Programme nicht zurecht
fn plain(p: PathBuf) -> PathBuf {
    let short = p.to_str().and_then(|t| t.strip_prefix(r"\\?\")).filter(|t| !t.starts_with("UNC")).map(PathBuf::from);
    short.unwrap_or(p)
}
/// Was es gibt, und wie man eines davon nennt
fn list(all: &[PathBuf]) -> String {
    let names: Vec<_> = all.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect();
    match &names[..] {
        [] => "Create one with 'skald new mygame', go into the folder of a game, or name its folder: \
               skald --game path/to/mygame …"
            .into(),
        [first, ..] => {
            format!("Here are: {}. Go into the folder of one, or name it: skald --game {first} …", names.join(", "))
        }
    }
}
/// Fast jeder Befehl legt etwas in `cache/` ab. Darf er das nicht, sagt das System nur, dass es nicht geht
pub fn hint(e: &anyhow::Error) {
    let denied = |e: &std::io::Error| {
        use std::io::ErrorKind::*;
        matches!(e.kind(), PermissionDenied | ReadOnlyFilesystem)
    };
    if e.chain().filter_map(|c| c.downcast_ref::<std::io::Error>()).any(denied) {
        eprintln!(
            "Skald keeps what it makes in the folder of the game, in cache/ and dist/. If you may not write there, move \
             the game into a folder of your own. If you may, another program has the file open."
        );
    }
}
/// Ausgaben unter `cache/` gehören in den Cache des Spiels, auch wenn der Befehl in einem anderen Ordner steht
pub fn output(root: &Path, p: PathBuf) -> PathBuf {
    let here = std::env::current_dir().is_ok_and(|d| d == root);
    if here || !p.starts_with("cache") { p } else { root.join(p) }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tree(PathBuf);
    impl Tree {
        fn new(name: &str, files: &[&str]) -> Self {
            let d = std::env::temp_dir().join(format!("skald-place-{name}-{}", std::process::id()));
            std::fs::remove_dir_all(&d).ok();
            std::fs::create_dir_all(&d).unwrap();
            // Kurznamen wie RUNNER~1 stören die Vergleiche
            let t = Self(plain(std::fs::canonicalize(d).unwrap()));
            for f in files {
                std::fs::create_dir_all(t.0.join(f).parent().unwrap()).unwrap();
                std::fs::write(t.0.join(f), "").unwrap();
            }
            t
        }
        /// Name des Spiels und sein Arbeitsordner, oder was daran nicht geht
        fn ask(&self, at: &str, named: Option<&str>) -> Result<(String, PathBuf), String> {
            let p = Place::find("engine".into(), &self.0.join(at), named).map_err(|e| e.to_string())?;
            Ok((p.game().map_err(|e| e.to_string())?.into(), p.root.dir.clone()))
        }
    }
    impl Drop for Tree {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }
    #[test]
    fn a_game_anywhere_is_found_from_inside_and_from_above() {
        let t = Tree::new("one", &["deep/mine/game.toml", "deep/mine/scenes/a.toml"]);
        let mine = t.0.join("deep/mine");
        let want = Ok(("mine".to_string(), mine.clone()));
        assert_eq!(t.ask("deep/mine", None), want);
        assert_eq!(t.ask("deep/mine/scenes", None), want);
        assert_eq!(t.ask("deep", None), want);
        assert_eq!(t.ask("deep/mine", Some("mine")), want);
        assert_eq!(t.ask("deep/mine/scenes", Some("..")), want);
        assert_eq!(t.ask("", Some("deep/mine")), want);
        assert_eq!(t.ask("", Some(mine.to_str().unwrap())), want);
        assert!(t.ask("", None).unwrap_err().starts_with("There is no game here."));
        assert!(t.ask("deep", Some("other")).unwrap_err().contains("no game 'other'. Here are: mine."));
    }
    #[test]
    fn several_games_have_to_be_named() {
        let t = Tree::new("two", &["a/game.toml", "b/game.toml"]);
        assert!(t.ask("", None).unwrap_err().starts_with("Which game? Here are: a, b."));
        assert_eq!(t.ask("", Some("b")), Ok(("b".into(), t.0.join("b"))));
    }
    #[test]
    fn games_of_a_workspace_share_it() {
        let t = Tree::new("shared", &["skald.toml", "games/a/game.toml", "examples/b/game.toml", "docs/x.md"]);
        for (at, named, game) in [
            ("docs", Some("a"), "a"),
            ("games/a", None, "a"),
            ("games/a", Some("b"), "b"),
            ("", Some("examples/b"), "b"),
            ("examples/b", None, "b"),
        ] {
            assert_eq!(t.ask(at, named), Ok((game.into(), t.0.clone())), "{at} {named:?}");
        }
        assert!(t.ask("docs", None).unwrap_err().starts_with("Which game? Here are: a, b."));
        std::fs::remove_file(t.0.join("examples/b/game.toml")).unwrap();
        assert_eq!(t.ask("docs", None), Ok(("a".into(), t.0.clone())));
    }
}
