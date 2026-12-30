use super::*;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("skald-packages-{name}-{}", std::process::id()));
        std::fs::create_dir_all(d.join("games/g")).unwrap();
        Self(d)
    }
    fn put(&self, rel: &str, text: &str) -> &Self {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
        self
    }
    fn load(&self, wanted: &str) -> Result<Packages> {
        Packages::load(&self.0, &self.0.join("games/g"), &toml::from_str(wanted).unwrap())
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn package(d: &Dir, home: &str, name: &str, version: &str, more: &str) {
    d.put(&format!("{home}/{name}/package.toml"), &format!("name='{name}'\nversion='{version}'\n{more}"));
}

#[test]
fn the_game_comes_first_then_its_packages() {
    let d = Dir::new("order");
    package(&d, "packages", "lamps", "1.2.0", "[needs]\nskald='0.1'\ntools='2'");
    package(&d, "packages", "tools", "2.1.0", "");
    package(&d, "games/g/packages", "tools", "2.4.0", "");
    d.put("packages/lamps/prefabs/post.toml", "").put("packages/lamps/characters/man.toml", "");
    d.put("games/g/packages/tools/scripts/x.luau", "").put("games/g/characters/man.toml", "");
    let p = d.load("lamps='1'").unwrap();
    assert_eq!(p.list.iter().map(|p| p.info.name.as_str()).collect::<Vec<_>>(), ["lamps", "tools"]);
    assert_eq!(p.list[1].info.version, Version([2, 4, 0]));
    assert!(p.path("prefabs/lamps/post.toml").unwrap().starts_with(d.0.join("packages")));
    assert!(p.path("scripts/tools/x.luau").unwrap().ends_with("packages/tools/scripts/x.luau"));
    assert!(p.path("characters/man.toml").unwrap().starts_with(d.0.join("games/g/characters")));
    assert_eq!(p.list("prefabs", "toml"), ["lamps/post"]);
    assert_eq!(p.list("characters", "toml"), ["man"]);
    assert!(p.path("prefabs/other.toml").unwrap().starts_with(d.0.join("games/g")));
}
#[test]
fn errors_name_who_needs_what() {
    let d = Dir::new("errors");
    package(&d, "packages", "lamps", "1.2.0", "[needs]\ntools='3'");
    package(&d, "packages", "tools", "2.1.0", "");
    let say = |w: &str| format!("{:#}", d.load(w).unwrap_err());
    assert!(say("lamps='1.3'").contains("game.toml needs 'lamps' 1.3, but"));
    assert!(say("lamps='1'").contains("the package 'lamps' needs 'tools' 3"));
    assert!(say("none='1'").contains("the package 'none' is missing"));
    assert!(say("'../lamps'='1'").contains("'../lamps' cannot be a package"));
}
#[test]
fn no_name_leaves_the_game_or_a_package() {
    let d = Dir::new("leave");
    package(&d, "packages", "lamps", "1.2.0", "");
    d.put("notes.toml", "").put("games/g/scripts/a.luau", "").put("packages/lamps/scripts/b.luau", "");
    let whole = d.0.join("notes.toml").to_string_lossy().into_owned();
    for p in [d.load("").unwrap(), d.load("lamps='1'").unwrap()] {
        for bad in ["../../notes.toml", "scripts/lamps/../../../../notes.toml", "..\\..\\notes.toml", whole.as_str()] {
            let e = p.path(bad).unwrap_err().to_string();
            assert!(e.contains("does not name a file of the game"), "{bad}: {e}");
            assert!(p.raw(bad).is_none() && p.allows(bad).is_err(), "{bad}");
        }
        assert!(p.path("scripts/a.luau").is_ok_and(|p| p.is_file()));
    }
    let p = d.load("lamps='1'").unwrap();
    assert!(p.path("scripts/lamps/b.luau").is_ok_and(|p| p.is_file()));
}
#[test]
fn a_game_may_link_its_models_and_a_package_may_not() {
    let d = scratch::Scratch::new("linked");
    d.put("shelf/box.skraw", "").put("shelf/a.luau", "").put("games/g/game.toml", "");
    d.put("packages/lamps/package.toml", "name='lamps'\nversion='1.0.0'\n").put("own/post.skraw", "");
    d.link("shelf", "games/g/models");
    d.link("shelf", "games/g/scripts");
    let load = || Packages::load(&d.0, &d.0.join("games/g"), &toml::from_str("lamps='1'").unwrap()).unwrap();
    let p = load();
    assert_eq!(p.raw("models/box.skraw"), Some(d.0.join("games/g").join("models/box.skraw")));
    assert!(p.allows("models/box.skraw").is_ok() && p.path("models/box.skraw").is_err());
    assert!(p.raw("scripts/a.luau").is_none() && p.allows("scripts/a.luau").is_err());
    d.link("own", "packages/lamps/models");
    let p = load();
    assert!(p.raw("models/post.skraw").is_none() && p.allows("models/post.skraw").is_err());
}
#[test]
fn two_packages_may_not_bring_the_same_thing() {
    let d = Dir::new("clash");
    package(&d, "packages", "a", "1.0.0", "");
    package(&d, "packages", "b", "1.0.0", "");
    d.put("packages/a/models/box.skraw", "").put("packages/b/models/box.skraw", "");
    let p = d.load("a='1'\nb='1'").unwrap();
    assert_eq!(p.clashes().len(), 1);
    d.put("games/g/models/box.skraw", "");
    assert!(p.clashes().is_empty());
    d.put("packages/a/models/yard/box.skraw", "").put("packages/b/models/yard/tub.skraw", "");
    assert!(p.clashes().is_empty());
    d.put("packages/b/models/yard/box.skraw", "");
    assert!(p.clashes()[0].contains("the model 'yard/box'"), "{:?}", p.clashes());
}
#[test]
fn the_scenes_of_a_package_are_its_examples() {
    let d = Dir::new("examples");
    package(&d, "packages", "lamps", "1.0.0", "");
    for f in ["scenes/demo.toml", "scenes/demo/more.toml", "scenes/second.toml", "scenes/.old.toml"] {
        d.put(&format!("packages/lamps/{f}"), "");
    }
    let p = d.load("lamps='1'").unwrap();
    assert_eq!(p.examples(), ["lamps/demo", "lamps/second"]);
    assert!(p.is_example("lamps/demo") && !p.is_example("demo") && !p.is_example("lamps/none"));
    assert!(p.brings("scenes/lamps/demo").is_some_and(|dir| dir.is_dir()));
    d.put("games/g/scenes/lamps/demo.toml", "");
    assert_eq!(p.examples(), ["lamps/second"]);
    assert!(p.brings("scenes/lamps/demo.toml").is_none());
}
#[test]
fn the_format_decides_what_skald_means() {
    let d = Dir::new("format");
    let [a, b, _] = manifest::skald().0;
    package(&d, "packages", "old", "1.0.0", "[needs]\nskald='0.1'");
    package(&d, "packages", "new", "1.0.0", &format!("format=2\n[needs]\nskald='{a}.{b}'"));
    package(&d, "packages", "late", "1.0.0", "format=2\n[needs]\nskald='900.1'");
    package(&d, "packages", "parts", "1.0.0", "format=2\nnative=['wings']");
    assert_eq!(d.load("old='1'\nnew='1'").unwrap().list.len(), 2);
    let say = |wanted: &str| format!("{:#}", d.load(wanted).unwrap_err());
    assert!(say("late='1'").contains("the package 'late' needs skald 900.1, this is"));
    assert!(say("parts='1'").contains("switches on 'wings' with native"));
    package(&d, "packages", "wheels", "1.0.0", "format=2\nnative=['cars']");
    assert!(d.load("wheels='1'").is_ok());
}
