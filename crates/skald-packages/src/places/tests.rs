use crate::{Lock, Locked, Package, Packages, Places, Version, scratch::Scratch, source::Asked, sum::Sum};
use anyhow::Result;
use std::{collections::BTreeMap, fs, path::Path};

const GIT: &str = "https://github.com/mira/lanterns";

struct Case {
    dir: Scratch,
    places: Places,
    lock: Lock,
}
impl Case {
    fn new(name: &str) -> Self {
        let dir = Scratch::new(&format!("places-{name}"));
        let at = |rel: &str| dir.0.join(rel);
        let places = Places { root: at("work"), game: at("work/games/g"), store: Some(at("store")) };
        dir.put("work/games/g/game.toml", "");
        Self { dir, places, lock: Lock::default() }
    }
    fn put(&self, folder: &str, name: &str, version: &str, needs: &str) {
        let text = format!("format = 2\nname = '{name}'\nversion = '{version}'\n[needs]\n{needs}");
        self.dir.put(&format!("{folder}/package.toml"), &text);
    }
    fn keep(&mut self, name: &str, version: &str, needs: &str, from: &str) {
        self.put("new", name, version, needs);
        self.dir.put("new/parts/lamp.luau", "return {}");
        let git = from.starts_with("git ");
        let locked = Locked {
            name: name.into(),
            version: Version::of(version).unwrap(),
            from: from.to_string().try_into().unwrap(),
            tag: git.then(|| "v1".into()),
            commit: git.then(|| "4be1c07f".repeat(5).try_into().unwrap()),
            sum: Some(Sum::of_folder(&self.dir.0.join("new")).unwrap()),
        };
        let to = self.dir.0.join("store").join(locked.folder().unwrap());
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::rename(self.dir.0.join("new"), to).unwrap();
        self.lock.package.push(locked);
    }
    fn take(&self, game: &str) -> Result<Packages> {
        let wanted: BTreeMap<String, Asked> = toml::from_str(game).unwrap();
        Packages::take(&self.places, &wanted, &self.lock)
    }
    fn says(&self, game: &str) -> String {
        format!("{:#}", self.take(game).unwrap_err())
    }
}
fn names(packs: &Packages) -> Vec<String> {
    packs.list.iter().map(|p| format!("{} {}", p.info.name, p.info.version)).collect()
}
fn stems(p: &Package, dir: &str) -> Vec<String> {
    p.list(dir).iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn the_lock_and_the_shared_store_say_where_a_package_is() {
    let mut c = Case::new("store");
    c.keep("racing", "1.1.0", "cars = '1.2'", "skald");
    c.keep("cars", "1.2.3", "", "skald");
    let packs = c.take("racing = '1.1'").unwrap();
    assert_eq!(names(&packs), ["racing 1.1.0", "cars 1.2.3"]);
    assert!(packs.list.iter().all(|p| p.dir.starts_with(c.dir.0.join("store")) && p.locked.is_some()));
    assert_eq!(packs.path("parts/lamp.luau").unwrap(), packs.list[0].dir.join("parts/lamp.luau"));
}
#[test]
fn a_folder_in_the_game_counts_before_the_store() {
    let mut c = Case::new("own");
    c.keep("cars", "1.2.3", "", "skald");
    c.put("work/packages/cars", "cars", "1.4.0", "");
    assert_eq!(names(&c.take("cars = '1.2'").unwrap()), ["cars 1.4.0"]);
    c.put("work/games/g/packages/cars", "cars", "1.5.0", "");
    let packs = c.take("cars = '1.2'").unwrap();
    assert_eq!(names(&packs), ["cars 1.5.0"]);
    assert!(packs.list[0].locked.is_none());
}
#[test]
fn a_folder_somewhere_else_is_named_by_its_path() {
    let c = Case::new("path");
    c.put("work/shared/tools", "tools", "0.3.0", "");
    let packs = c.take("tools = { path = '../../shared/tools' }").unwrap();
    assert_eq!(packs.list[0].dir, c.dir.0.join("work/shared/tools"));
    assert!(c.says("tools = { path = '../tools' }").contains("there is no package.toml in"));
    assert!(c.says("other = { path = '../../shared/tools' }").contains("the name is 'tools', but 'other' is asked"));
}
#[test]
fn what_is_missing_is_one_sentence_with_the_command() {
    let mut c = Case::new("missing");
    let e = c.says("cars = '1.2'");
    assert!(e.starts_with("game.toml needs 'cars': the package 'cars' is missing. Run 'skald package fetch'"), "{e}");
    c.keep("racing", "1.1.0", "cars = '1.2'", "skald");
    assert!(c.says("racing = '1'").starts_with("the package 'racing' needs 'cars': the package 'cars' is missing"));
    fs::remove_dir_all(c.dir.0.join("store")).unwrap();
    assert!(c.says("racing = '1'").contains("the package 'racing' is missing. Run 'skald package fetch'"));
}
#[test]
fn a_lock_that_no_longer_fits_game_toml_is_noticed() {
    let mut c = Case::new("stale");
    c.keep("lanterns", "0.4.0", "", &format!("git {GIT}"));
    c.keep("cars", "1.2.3", "", "skald");
    let git = |at: &str| format!("lanterns = {{ git = '{GIT}', {at} }}");
    for fits in ["tag = 'v1'", "rev = '4be1c07f'", "rev = '4be1c07f4be1'"] {
        assert_eq!(names(&c.take(&git(fits)).unwrap()), ["lanterns 0.4.0"], "{fits}");
    }
    for game in [git("tag = 'v2'"), git("rev = '4be1c07e'"), "lanterns = '0.4'".into(), "cars = '2'".into()] {
        let e = c.says(&game);
        assert!(e.contains("which is not what game.toml says now. Run 'skald package fetch'"), "{game}: {e}");
    }
    assert!(c.says(&git("tag = 'v2'")).contains(&format!("lanterns 0.4.0 from git {GIT} with the tag v1")));
}
#[test]
fn hidden_files_of_a_package_are_not_loaded() {
    let c = Case::new("hidden");
    c.put("work/packages/lamps", "lamps", "1.0.0", "");
    for file in ["parts/post.luau", "parts/.old.luau", ".git/x.luau", "scripts/.trash/a.luau", "models/.box.skraw"] {
        c.dir.put(&format!("work/packages/lamps/{file}"), "");
    }
    let packs = c.take("lamps = '1'").unwrap();
    let lamps = &packs.list[0];
    assert_eq!(stems(lamps, "parts"), ["post.luau"]);
    assert!(lamps.walk("scripts").is_empty() && lamps.file("parts/.old.luau").is_none());
    assert!(lamps.file("parts/post.luau").is_some());
    let own = |rel: &str| packs.path(rel).unwrap().starts_with(&c.places.game);
    assert!(own("models/.box.skraw") && packs.raw("models/.box.skraw").is_none());
    assert!(!own("parts/post.luau") && own("scripts/lamps/.trash/a.luau"));
    assert_eq!(packs.list("parts", "luau"), ["post"]);
}
#[test]
fn a_package_for_an_older_skald_still_starts() {
    let c = Case::new("older");
    c.put("work/packages/lamps", "lamps", "1.0.0", "skald = '0.0.1'");
    assert_eq!(names(&c.take("lamps = '1'").unwrap()), ["lamps 1.0.0"]);
}
#[test]
fn a_game_without_packages_reads_no_lock() {
    let c = Case::new("none");
    c.dir.put("work/games/g/packages.lock", "<<<<<<< ours");
    let load = |game: &str| Packages::load(&c.places.root, &c.places.game, &toml::from_str(game).unwrap());
    assert!(load("").unwrap().is_empty());
    assert!(format!("{:#}", load("cars = '1'").unwrap_err()).contains("error in packages.lock"));
}
#[test]
fn ways_with_dots_are_straightened() {
    let straight = |p: &str| super::straight(Path::new(p));
    assert_eq!(straight("a/b/../c/./d"), Path::new("a/c/d"));
    assert_eq!(straight("../a/../../b"), Path::new("../../b"));
}
