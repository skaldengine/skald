#[allow(dead_code)]
mod support;

use skald_core::{
    assets::Assets,
    effects::Library,
    files::{Workspace, walk},
    scene::object::Owner,
    script::{Game, gather},
};
use std::{fs, path::PathBuf};
use support::run;

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const POINTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../skald-packages/tests/files/points");

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-points-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        for from in walk(POINTS) {
            let to = dir.join(from.strip_prefix(POINTS).unwrap());
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
        Self(dir)
    }
    fn play(&self, game: &str) -> (Assets, Game) {
        let a = Assets::open(&Workspace::shared(HOME, &self.0), game).unwrap();
        let mut g = Game::new(&a, "start", Default::default()).unwrap();
        run(&mut g, &a, 2);
        (a, g)
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn text(a: &Assets, language: &str, key: &str) -> String {
    a.texts.select(language, &[]).unwrap();
    a.texts.raw(key, None).unwrap_or_default()
}
fn shares(g: &Game, name: &str) -> bool {
    g.net.as_ref().unwrap().borrow().rules.state().fields.iter().any(|f| f.name == name)
}

#[test]
fn everything_a_package_brings_works_in_a_game() {
    let place = Place::new("plain");
    let (a, mut g) = place.play("plain");
    assert_eq!(g.eval("return lamps.power('hall'), lamps.least").unwrap(), "60 1");
    assert_eq!(g.eval("lamps.night(true) return lamps.night()").unwrap(), "true");
    assert!(shares(&g, "lamps_night") && !shares(&g, "lamps_own"));
    assert_eq!(g.eval("return input:pressed('lamp')").unwrap(), "false");
    assert_eq!(g.eval("return settings:get('lamps.glow')").unwrap(), "5");
    assert_eq!(
        (text(&a, "en", "lamp.on"), text(&a, "de", "lamp.off")),
        ("The lamp is on".into(), "Die Lampe ist aus".into())
    );
    assert_eq!(Library::load(&a).unwrap().get("lamp_glow").unwrap().range, 7.0);
    let found = gather(&a.packs);
    assert_eq!(found.failed, Vec::<String>::new());
    let flicker = found.all.find("lamp_flicker").unwrap();
    assert_eq!((&flicker.from, flicker.fields.len()), (&Owner::Package("lamps".into()), 1));
    let (forms, wrong) = a.packs.folders();
    assert_eq!((forms.len(), forms[0].title.as_str(), wrong), (1, "Lamps", vec![]));
    assert!(a.packs.pages().iter().any(|p| p.address() == "lamps/lamps"));
}
#[test]
fn a_game_overrides_every_default() {
    let place = Place::new("own");
    let (a, mut g) = place.play("own");
    assert_eq!(g.eval("return lamps.power('hall')").unwrap(), "5");
    assert!(shares(&g, "lamps_night") && shares(&g, "lamps_own"));
    assert_eq!(a.desk.settings.actions.get("lamp").unwrap().keys, ["KeyK"]);
    assert_eq!(g.eval("return settings:get('lamps.glow')").unwrap(), "8");
    assert_eq!((text(&a, "en", "lamp.on"), text(&a, "en", "lamp.off")), ("Bright".into(), "The lamp is off".into()));
    assert_eq!(text(&a, "de", "lamp.on"), "Bright");
    assert_eq!(Library::load(&a).unwrap().get("lamp_glow").unwrap().range, 3.0);
    assert_eq!(a.packs.folders().0[0].title, "My lamps");
    let pages = a.packs.pages();
    assert_eq!((pages[0].address().as_str(), pages[0].title()), ("lamps", "My own lamps"));
}
