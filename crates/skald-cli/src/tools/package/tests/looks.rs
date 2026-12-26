use super::*;
use skald_fetch::LIST_OF_EXAMPLES;

#[test]
fn a_search_finds_what_suits_and_says_what_does_not() {
    let mut b = racing("search");
    b.publish("skald", "race_tracks 1.0.0", &[]);
    b.publish("skald", "later 1.0.0 skald@99", &[]);
    b.publish("studio", "racing_kit 1.0.0", &[]);
    let found = |args: Value| b.run("package.search", args);
    assert_eq!(names(&found(json!({"text": "racing"}))["found"]), ["racing", "racing_kit"]);
    assert_eq!(names(&found(json!({"text": ["has", "race"]}))["found"]), ["race_tracks"]);
    assert_eq!(names(&found(json!({"from": "studio"}))["found"]), ["racing_kit"]);
    assert_eq!(names(&found(json!({"tag": "Tested", "text": "cars"}))["found"]), ["cars"]);
    let all = found(json!({}));
    assert_eq!(names(&all["found"]), ["cars", "race_tracks", "racing", "racing_kit"]);
    assert!(all["left_out"].as_str().unwrap().starts_with("1 that"), "{all}");
    let later = found(json!({"text": "later", "all": true}));
    assert!(later["found"][0]["why_not"].is_string(), "{later}");
    b.run("package.add", json!({"what": "cars"}));
    assert_eq!(b.run("package.search", json!({"text": "cars"}))["found"][0]["in_game"], json!(true));
    b.publish(LIST_OF_EXAMPLES, "garden 0.1.0", &[]);
    let v = b.run("package.search", json!({"kind": "example"}));
    assert_eq!(names(&v["found"]), Vec::<String>::new(), "a package in the list of examples is none");
}
#[test]
fn a_package_shows_what_it_is_before_and_after_it_came() {
    let b = racing("show");
    let v = b.run("package.show", json!({"name": "racing"}));
    assert_eq!((&v["version"], &v["needs"], v.get("here")), (&json!("1.1.0"), &json!({"cars": "1.2"}), None));
    assert_eq!((&v["brings"]["scripts"], v.get("changed")), (&json!(1), None));
    b.run("package.add", json!({"what": "racing"}));
    let v = b.run("package.show", json!({"name": "racing"}));
    assert!(v["here"]["read"].as_str().unwrap().ends_with("/README.md"), "{v}");
    b.folder("work/packages/fog", "fog 0.1.0", &[]);
    let v = b.run("package.show", json!({"name": "fog"}));
    assert_eq!((&v["about"], &v["here"]["from"]), (&json!("Has fog"), &json!("folder")));
    assert!(b.says("package.show", json!({"name": "racin"})).contains("did you mean 'racing'?"));
}
#[test]
fn a_package_knows_why_it_is_there() {
    let b = racing("why");
    b.run("package.add", json!({"what": "racing"}));
    let v = b.run("package.why", json!({"name": "cars"}));
    assert_eq!(v["because"], json!(["racing 1.1.0 needs cars 1.2"]));
    assert_eq!(v["ways"], json!([["game.toml", "racing", "cars"]]));
    assert_eq!(b.run("package.why", json!({"name": "racing"}))["because"], json!(["game.toml names racing 1.1"]));
    assert!(b.says("package.why", json!({"name": "fog"})).contains("does not use 'fog'"));
}
#[test]
fn without_a_game_the_folders_are_listed() {
    let b = Bench::new("no-game");
    b.folder("work/packages/fog", "fog 0.1.0", &[]);
    let mut shop = b.shop();
    shop.game = Err("Which game?".into());
    let v = on(&mut shop, "package.list", &Args::default()).unwrap();
    assert_eq!((names(&v["folders"]), v.get("packages")), (vec!["fog".into()], None));
    let e = on(&mut shop, "package.add", &Args::from(json!({"what": "fog"}))).unwrap_err();
    assert!(format!("{e:#}").contains("Which game?"));
}
#[test]
fn a_game_from_before_the_lock_goes_on() {
    let b = Bench::new("before");
    b.put("work/packages/rain/package.toml", "name = \"rain\"\nversion = \"1.2.0\"\n[needs]\nskald = \"0.1\"\n");
    b.game("title = \"G\"\nstart = \"start\"\n[packages]\nrain = \"1.2\"\n");
    let before = b.both();
    let v = b.run("package.list", json!({}));
    assert_eq!((&v["packages"][0]["version"], v.get("warnings")), (&json!("1.2.0"), None));
    assert_eq!(b.run("package.fetch", json!({}))["loaded"], json!([]));
    assert_eq!(b.both(), before);
}
