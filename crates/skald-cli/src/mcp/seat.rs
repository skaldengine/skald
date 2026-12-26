use crate::place::Place;
use anyhow::{Result, anyhow};
use skald_core::files::Workspace;
use std::path::{Path, PathBuf};

const HOW: &str = "Over MCP: the tool 'project' with the command 'new' begins a game, with 'open' it goes to another";

pub struct Seat {
    pub home: PathBuf,
    pub at: PathBuf,
    place: Result<(Workspace, String), String>,
}
impl Seat {
    pub fn new(home: &Path, at: &Path, named: Option<&str>) -> Self {
        let place = find(home, at, named).map_err(|e| format!("{e:#}. {HOW}"));
        Self { home: home.into(), at: at.into(), place }
    }
    pub fn game(&self) -> Result<(&Workspace, &str)> {
        self.place.as_ref().map(|(root, game)| (root, game.as_str())).map_err(|e| anyhow!("{e}"))
    }
    pub fn dir(&self) -> Option<PathBuf> {
        self.game().ok().map(|(root, game)| root.game(game))
    }
    pub fn open(&mut self, name: &str) -> Result<PathBuf> {
        let (root, game) = find(&self.home, &self.at, Some(name))?;
        let dir = root.game(&game);
        self.place = Ok((root, game));
        Ok(dir)
    }
}
fn find(home: &Path, at: &Path, named: Option<&str>) -> Result<(Workspace, String)> {
    let place = Place::find(home.into(), at, named)?;
    let game = place.game()?.to_string();
    Ok((place.root, game))
}

#[test]
fn it_begins_without_a_game_and_changes_between_games() {
    let top = std::env::temp_dir().join(format!("skald-seat-{}", std::process::id()));
    std::fs::remove_dir_all(&top).ok();
    std::fs::create_dir_all(&top).unwrap();
    let mut seat = Seat::new(&top, &top, None);
    assert!(seat.game().unwrap_err().to_string().contains("'new' begins a game") && seat.dir().is_none());
    for name in ["one", "two"] {
        std::fs::create_dir_all(top.join(name)).unwrap();
        std::fs::write(top.join(name).join("game.toml"), "").unwrap();
        assert!(seat.open(name).unwrap().ends_with(name));
        assert_eq!(seat.game().unwrap().1, name);
    }
    assert!(seat.open("three").is_err());
    assert_eq!(seat.game().unwrap().1, "two");
    std::fs::remove_dir_all(&top).ok();
}
