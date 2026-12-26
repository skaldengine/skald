use super::*;
use crate::tools::{TestOpts, check, hints, test};
use skald_core::files::walk;
use std::{fs, path::PathBuf};

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const OLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/old");
const WORDS: &str = "weich rein raus halt an aus frei drehen_aus angriff taumeln tot szene staub glut brocken funke \
    flamme gischt hieb hand_links punkte blick ende linse zeit held_waffe clip:an clip:aus clip:frei clip:drehen_aus";

struct Place(PathBuf);
impl Place {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("skald-old-words-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let kind = skald_start::kind("cards").unwrap();
        skald_start::assets(&dir, kind).unwrap();
        for from in walk(OLD) {
            let to = dir.join(from.strip_prefix(OLD).unwrap());
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
        let materials = kind.files.iter().find(|f| f.0 == "materials.toml").unwrap();
        fs::write(dir.join("materials.toml"), materials.1).unwrap();
        fs::rename(dir.join("sounds/slide.wav"), dir.join("sounds/hieb_1.wav")).unwrap();
        Self(dir)
    }
    fn has(&self, file: &str) -> bool {
        self.0.join(file).exists()
    }
    fn left(&self) -> Vec<String> {
        let mut all = vec![];
        for f in walk(&self.0).into_iter().filter(|f| !f.starts_with(self.0.join("cache"))) {
            if f.ends_with("materials.toml") || !f.extension().is_some_and(|e| e == "toml" || e == "luau") {
                continue;
            }
            let text = fs::read_to_string(&f).unwrap();
            let words = text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | ':')));
            let old = words.map(|w| w.trim_end_matches(':')).filter(|w| WORDS.split_whitespace().any(|old| old == *w));
            all.extend(old.map(|w| format!("{}: {w}", f.display())));
        }
        all
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn an_old_game_with_every_renamed_word_plays_on_after_the_upgrade() {
    let place = Place::new();
    let before: String = walk(OLD).iter().map(|f| fs::read_to_string(f).unwrap()).collect();
    let missing: Vec<_> = WORDS.split_whitespace().filter(|w| !before.contains(w)).collect();
    assert!(missing.is_empty(), "the old game lacks {missing:?}");
    let (root, game) = Workspace::of(HOME, &place.0);
    let hinted = || hints(&root, &game).unwrap().iter().any(|h| h.contains("skald upgrade"));
    assert!(hinted(), "nobody says that the game is old");

    let told = run(&root, &game, &Opts { dry: false, objects: false, packages: false }).unwrap();
    let look = told["look_at"].as_array().unwrap();
    assert!(look.len() == 1 && look[0]["why"].as_str().unwrap().contains("migrate.luau"), "{told:#}");
    assert_eq!(place.left(), Vec::<String>::new());
    assert!(place.has("effects/sparks.toml") && !place.has("effects/funke.toml"));
    assert!(place.has("sounds/swing_1.wav") && !place.has("sounds/hieb_1.wav"));
    assert!(place.has("characters/held.toml"), "a file that belongs to the game was renamed");
    assert!(!hinted(), "the game still counts as old");

    plays(&root, &game);
    assert!(!fs::read_to_string(place.0.join("game.toml")).unwrap().contains("format"), "nobody asked for objects");
    run(&root, &game, &Opts { dry: false, objects: true, packages: false }).unwrap();
    assert!(fs::read_to_string(place.0.join("game.toml")).unwrap().contains("format = 2"));
    plays(&root, &game);
}
fn plays(root: &Workspace, game: &str) {
    assert_eq!(check(root, game, true).unwrap(), Vec::<String>::new());
    let bots = test(root, game, TestOpts::default(), |_| ()).unwrap();
    assert!(bots.len() == 1 && bots[0].ok, "{}", bots[0].line());
    assert!(bots[0].text.contains("hero beat the foe"), "{}", bots[0].text);
}
