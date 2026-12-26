use super::Hand;
use skald_core::files::Workspace;
use skald_editor::{
    Editor,
    log::{Level, Line, Origin},
};
use skald_packages::moved;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const ADD: &str = "Add the package platformer";
const UPGRADE: &str = "Bring the game up to date";

struct Game(PathBuf);
impl Game {
    fn old(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-old-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let game = Self(dir);
        game.put("game.toml", "title = \"Old\"\nstart = \"start\"\n");
        game.put("scenes/start.toml", "[[entity]]\nname = \"hero\"\n");
        let script = "local p = require(\"skald/platformer\")\nfx:burst({ kind = \"staub\", count = 3 })\n";
        game.put("scripts/start.luau", script);
        game
    }
    fn put(&self, file: &str, text: &str) {
        let at = self.0.join(file);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }
    fn open(&self) -> Hand {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let (root, game) = Workspace::of(&home, &self.0);
        let mut ed = Editor::new(root, &game);
        ed.docs.apart();
        ed.docs.open("start").unwrap();
        ed.projects.packages.still = true;
        Hand::with(ed)
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn says(h: &mut Hand, text: &str) {
    let (at, who) = (SystemTime::now(), Origin::Script);
    h.shell.ed.log.push(Line { level: Level::Error, text: text.into(), at, times: 1, who });
    h.shell.ed.show.push("console".into());
    h.frames(6);
}
fn asked(h: &Hand) -> Option<String> {
    h.shell.ed.projects.packages.asked()
}
fn message() -> String {
    format!("error in scripts/start.luau:1: {}", moved::module("skald/platformer").unwrap())
}

#[test]
fn a_message_about_a_moved_module_adds_the_package_with_one_click() {
    let game = Game::old("message");
    let mut h = game.open();
    says(&mut h, &message());
    h.picture("package_in_console");
    h.click(ADD);
    assert_eq!(asked(&h).unwrap(), "package add -- platformer");
    assert!(h.shell.find_text(ADD).is_none(), "it can be pressed twice");
}
#[test]
fn a_game_that_cannot_be_loaded_shows_the_same_button() {
    let game = Game::old("box");
    let mut h = game.open();
    h.shell.ed.play.error = Some(message());
    h.frames(6);
    h.at("The game could not be loaded");
    h.picture("package_in_the_way");
    h.click(ADD);
    assert_eq!(asked(&h).unwrap(), "package add -- platformer");
    h.at("Taking platformer into the game");
}
#[test]
fn whoever_has_the_package_is_not_asked_to_add_it() {
    let game = Game::old("there");
    let mut h = game.open();
    says(&mut h, &message());
    h.at(ADD);
    game.put("game.toml", "title = \"Old\"\nstart = \"start\"\n[packages]\nplatformer = \"0.1\"\n");
    h.frames(6);
    assert!(h.shell.find_text(ADD).is_none());
}
fn hint(h: &mut Hand) -> String {
    let hint = (0..500).find_map(|_| {
        std::thread::sleep(Duration::from_millis(20));
        h.frames(1);
        h.shell.ed.projects.packages.hint().cloned()
    });
    hint.expect("nobody says that the game is old")
}
#[test]
fn a_half_upgraded_game_that_does_not_load_says_so_and_how_to_go_on() {
    let game = Game::old("half");
    game.put("game.toml", "title = \"Old\"\nengine = \"0.3.0\"\nstart = \"start\"\n");
    game.put(".upgrade/journal.json", "{}");
    let mut h = game.open();
    let hint = hint(&mut h);
    assert!(hint.contains("interrupted") && hint.contains("skald upgrade --undo"), "{hint}");
    h.shell.ed.play.error = Some("no such object".into());
    h.frames(6);
    h.click(UPGRADE);
    assert_eq!(asked(&h).unwrap(), "upgrade --packages");
}
#[test]
fn the_note_about_a_half_upgraded_game_goes_once_its_files_are_back() {
    let game = Game::old("whole_again");
    game.put("game.toml", "title = \"Old\"\nengine = \"0.3.0\"\nstart = \"start\"\n");
    game.put(".upgrade/journal.json", "{}");
    let mut h = game.open();
    hint(&mut h);
    fs::remove_dir_all(game.0.join(".upgrade")).unwrap();
    let gone = (0..500).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        h.frames(1);
        h.shell.ed.projects.packages.hint().is_none()
    });
    assert!(gone, "the note stays although no upgrade is open");
}
#[test]
fn a_game_with_old_words_is_brought_up_to_date_with_one_click() {
    let game = Game::old("words");
    let mut h = game.open();
    let hint = hint(&mut h);
    says(&mut h, &hint);
    h.click(UPGRADE);
    assert_eq!(asked(&h).unwrap(), "upgrade --packages");
}
