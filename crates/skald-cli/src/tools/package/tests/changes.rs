use super::*;

#[test]
fn a_package_comes_with_what_it_needs() {
    let b = racing("add");
    let v = b.there_and_back("package.add", json!({"what": "racing"}));
    let change = json!({"file": "game.toml", "key": "packages.racing", "old": null, "new": "1.1"});
    assert_eq!(v["changed"], json!([change]));
    assert_eq!(names(&v["installed"]), ["racing", "cars"]);
    assert_eq!((&v["installed"][1]["because"], &v["undo"]), (&json!("racing"), &json!("Add racing")));
    let read = v["read"].as_str().unwrap();
    assert!(read.contains("/racing-1.1.0-") && read.ends_with("/README.md"), "{read}");
    assert_eq!(b.lock(), ["cars 1.2.3 skald", "racing 1.1.0 skald"]);
    assert_eq!(*b.loads.borrow(), ["cars 1.2.3", "racing 1.1.0"]);
    assert!(b.says("package.add", json!({"what": "racing"})).contains("already names 'racing'"));
}
#[test]
fn an_old_game_gets_what_left_the_engine() {
    let mut b = Bench::new("left");
    b.publish("skald", "platformer 0.1.0", &[]);
    b.publish("skald", "effects 0.1.1", &[]);
    b.put("work/games/g/scripts/start.luau", "require(\"skald/platformer\")\nfx:play(\"slash_sword\")\n");
    let missing = || crate::tools::upgrade::missing(&b.dir.join("work/games/g"));
    assert_eq!(missing(), ["effects", "platformer"]);
    take_all(&mut b.shop(), &missing()).unwrap();
    assert_eq!(b.lock(), ["effects 0.1.1 skald", "platformer 0.1.0 skald"]);
    assert_eq!(missing(), Vec::<String>::new());
}
#[test]
fn the_rest_of_game_toml_stays_as_it_is() {
    let mut b = racing("bytes");
    b.publish("skald", "lamps 1.0.0", &[]);
    for game in [
        "title = \"G\"\nstart = \"start\"\n",
        "title = \"G\" # mine\r\nstart = \"start\"\r\n\r\n[packages] # shared\r\n\r\n[save]\r\nslots = 3\r\n",
        "start = \"start\"\ntitle = \"G\"\npackages = { cars = \"1.2\" }",
        "start = \"start\"\ntitle = \"G\"\n[packages]\n# fast\ncars = \"1.2\" # yes\n\n[build]\nname = \"G\"\n",
    ] {
        b.game(game);
        std::fs::remove_file(b.dir.join("work/games/g/packages.lock")).ok();
        b.there_and_back("package.add", json!({"what": ["racing", "lamps@1.0"], "yes": true}));
        let text = b.both().0.unwrap();
        assert_eq!(text.contains("\r\n"), game.contains("\r\n"), "{text}");
        let table: toml::Table = text.parse().unwrap();
        assert_eq!(table["packages"]["racing"].as_str(), Some("1.1"), "{text}");
        assert_eq!(text.contains('#'), game.contains('#'), "{text}");
        b.there_and_back("package.remove", json!({"name": "racing"}));
        b.there_and_back("package.remove", json!({"name": "lamps"}));
        let table: toml::Table = b.both().0.unwrap().parse().unwrap();
        let left = table.get("packages").map_or(0, |p| p.as_table().unwrap().len());
        assert_eq!((left, b.lock().len()), (usize::from(game.contains("cars")), left), "{game}");
    }
}
#[test]
fn a_new_version_comes_only_when_it_is_asked_for() {
    let mut b = racing("update");
    b.run("package.add", json!({"what": "racing"}));
    b.publish("skald", "cars 1.3.0", &[]);
    b.publish("skald", "racing 2.0.0 cars@1.2", &[]);
    assert_eq!(b.run("package.fetch", json!({}))["changed"], json!([]));
    let list = b.run("package.list", json!({}));
    assert!(list["packages"][0]["newer"].as_str().unwrap().contains("cars 1.3.0 exists"), "{list}");
    let v = b.there_and_back("package.update", json!({}));
    let change = json!({"file": "packages.lock", "key": "cars", "old": "1.2.3", "new": "1.3.0"});
    assert_eq!(v["changed"], json!([change]));
    assert_eq!(b.lock(), ["cars 1.3.0 skald", "racing 1.1.0 skald"]);
    let v = b.there_and_back("package.update", json!({"name": "racing", "major": true}));
    assert_eq!((&v["changed"][0]["old"], &v["changed"][0]["new"]), (&json!("1.1"), &json!("2.0")));
    assert_eq!(b.lock(), ["cars 1.3.0 skald", "racing 2.0.0 skald"]);
    let v = b.run("package.update", json!({}));
    assert_eq!((&v["changed"], v.get("undo")), (&json!([]), None));
    assert!(b.says("package.update", json!({"name": "fog"})).contains("does not use 'fog'"));
}
#[test]
fn what_the_game_still_uses_is_not_removed() {
    let b = racing("remove");
    b.run("package.add", json!({"what": "racing"}));
    b.put("work/games/g/scenes/start.toml", "[[entity]]\nname = \"a\"\nparts.cars_part = {}\n");
    b.put("work/games/g/cache/old.toml", "parts.racing_part = {}\n");
    assert!(b.says("package.remove", json!({"name": "racing"})).contains("scenes/start.toml:3"));
    let said = b.says("package.remove", json!({"name": "cars"}));
    assert!(said.contains("game.toml does not name 'cars', it is there because racing needs it"), "{said}");
    b.run("package.add", json!({"what": "cars@1.2"}));
    let v = b.there_and_back("package.remove", json!({"name": "racing"}));
    assert_eq!((names(&v["removed"]), b.lock()), (vec!["racing".into()], vec!["cars 1.2.3 skald".to_string()]));
    let v = b.there_and_back("package.remove", json!({"name": "cars", "anyway": true}));
    assert!(v["warnings"][0].as_str().unwrap().contains("still used in scenes/start.toml:3"), "{v}");
    assert_eq!(b.both().1, None);
    assert!(b.says("package.remove", json!({"name": "cars"})).contains("does not use 'cars'"));
}
#[test]
fn a_package_that_a_script_requires_is_not_removed() {
    let b = racing("required");
    b.run("package.add", json!({"what": "racing"}));
    for line in ["local r = require(\"@racing\")", "local h = require('@racing/hud')", "local r = require [[@racing]]"]
    {
        b.put("work/games/g/scripts/start.luau", &format!("local n = 1\n{line}\n"));
        let said = b.says("package.remove", json!({"name": "racing"}));
        assert!(said.contains("still uses racing: scripts/start.luau:2"), "{line}: {said}");
    }
    b.put("work/games/g/scripts/start.luau", "local r = require(\"@racing_old\")\n");
    b.there_and_back("package.remove", json!({"name": "racing"}));
}
#[test]
fn a_name_with_a_mistake_is_answered_with_a_near_one() {
    let b = racing("near");
    let said = b.says("package.add", json!({"what": "racin"}));
    assert!(said.contains("did you mean 'racing'?") && said.contains("skald package new racin"), "{said}");
    assert!(b.says("package.add", json!({"what": "Racing"})).contains("only a-z"));
    assert!(b.says("package.add", json!({"what": "racing@new"})).contains("'new' is not a version"));
    assert!(b.says("package.add", json!({"what": "racing", "tag": "v1"})).contains("--tag belongs to an address"));
    assert!(b.says("package.add", json!({"what": GIT})).contains("a tag or a commit"));
    assert!(b.says("package.add", json!({"what": []})).contains("say what to add"));
    b.game("title = \"G\"\nstart = \"start\"\n[packages]\nracing = \"new\"\n");
    assert!(b.says("package.list", json!({})).contains("'new' is not a version"));
}
#[test]
fn packages_that_are_not_here_are_fetched_as_the_lock_says() {
    let mut b = racing("fetch");
    b.run("package.add", json!({"what": "racing"}));
    b.publish("skald", "cars 1.2.9", &[]);
    let before = b.both();
    std::fs::remove_dir_all(b.dir.join("store")).unwrap();
    let list = b.run("package.list", json!({}));
    assert!(list["warnings"][0].as_str().unwrap().contains("skald package fetch"), "{list}");
    assert_eq!(b.run("package.fetch", json!({"dry": true}))["would_load"], json!(["cars 1.2.3", "racing 1.1.0"]));
    assert!(!b.dir.join("store").exists());
    assert_eq!(b.run("package.fetch", json!({}))["loaded"], json!(["cars 1.2.3", "racing 1.1.0"]));
    let again = b.run("package.fetch", json!({}));
    assert_eq!((&again["loaded"], &again["there"]), (&json!([]), &json!(2)));
    assert_eq!(b.both(), before);
    std::fs::remove_file(b.dir.join("work/games/g/packages.lock")).unwrap();
    b.there_and_back("package.fetch", json!({}));
    assert_eq!(b.lock(), ["cars 1.2.9 skald", "racing 1.1.0 skald"]);
}
