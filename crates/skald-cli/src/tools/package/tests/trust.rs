use super::*;

#[test]
fn a_package_of_somebody_else_is_shown_before_it_comes() {
    let b = Bench::with_lamps("ask");
    let before = b.both();
    let v = b.run("package.add", json!({"what": "lamps"}));
    assert_eq!((names(&v["ask"]), v.get("changed"), v.get("installed")), (vec!["lamps".into()], None, None));
    let card = &v["ask"][0];
    assert_eq!((&card["by"], &card["official"], &card["bytes"]), (&json!("mira"), &json!(false), &json!(400_000)));
    assert_eq!((b.both(), b.loads.borrow().len()), (before, 0));
    let v = b.run("package.add", json!({"what": "lamps", "dry": true}));
    assert_eq!(v["would_ask"], json!(["lamps"]));
    b.there_and_back("package.add", json!({"what": "lamps", "yes": true}));
}
#[test]
fn a_new_game_gets_the_question_and_not_a_silent_nothing() {
    let b = Bench::with_lamps("ask-new");
    b.game("title = \"G\"\nstart = \"start\"\n[packages]\nlamps = \"1.0\"\n");
    let before = b.both();
    let asks = fetch_all(&mut b.shop(), false).unwrap();
    assert_eq!(asks.iter().map(|c| (c.name.as_str(), c.official)).collect::<Vec<_>>(), [("lamps", false)]);
    assert_eq!((b.both(), b.loads.borrow().len()), (before, 0));
    assert!(fetch_all(&mut b.shop(), true).unwrap().is_empty());
    assert_eq!((b.lock(), b.loads.borrow().len()), (vec!["lamps 1.0.0 skald".into()], 1));
    assert!(fetch_all(&mut b.shop(), false).unwrap().is_empty());
}
#[test]
fn an_update_asks_only_when_it_brings_something_new() {
    let mut b = Bench::with_lamps("ask-again");
    b.run("package.add", json!({"what": "lamps", "yes": true}));
    b.publish("skald", "lamps 1.0.1", &[]);
    assert_eq!(b.run("package.update", json!({}))["changed"][0]["new"], json!("1.0.1"));
    b.publish("skald", "lamps 1.0.2", &[("shaders/own_lamp.slang", "")]);
    assert_eq!(names(&b.run("package.update", json!({}))["ask"]), ["lamps"]);
    b.publish("skald", "lamps 1.0.3", &[("shaders/own_lamp.slang", ""), ("uses", ""), ("net.toml", "")]);
    let v = b.run("package.update", json!({}));
    assert_eq!(v["ask"][0]["uses"], json!(["network"]));
    b.there_and_back("package.update", json!({"yes": true}));
    assert_eq!(b.lock(), ["lamps 1.0.3 skald"]);
}
#[test]
fn whoever_adds_a_package_sees_that_it_may_use_the_network() {
    let mut b = Bench::new("network");
    b.publish("skald", "match 1.0.0", &[("uses", ""), ("scripts/init.luau", "return require(\"@skald/match\")")]);
    b.publish("skald", "quiet 1.0.0", &[("uses", "")]);
    b.publish("skald", "lamps 1.0.0", &[("uses", "")]);
    let v = b.run("package.add", json!({"what": "match"}));
    assert_eq!((&v["installed"][0]["uses"], v.get("warnings")), (&json!(["network"]), None));
    let v = b.run("package.add", json!({"what": "quiet"}));
    assert!(v["warnings"][0].as_str().unwrap().contains("quiet 1.0.0 may use the network"), "{v}");
    let said = b.says("package.add", json!({"what": "lamps", "yes": true}));
    assert!(said.contains("its list does not say so. Nothing was changed"), "{said}");
    b.folder("work/packages/fog", "fog 0.1.0", &[("uses", "")]);
    assert_eq!(b.run("package.add", json!({"what": "fog"}))["installed"][0]["uses"], json!(["network"]));
}
#[test]
fn the_card_says_who_what_and_how_large() {
    let card = |value: Value| Card::deserialize(value).unwrap();
    let racing = card(json!({
        "name": "racing", "version": "1.1.0", "by": "Skald", "official": true, "from": "skald", "bytes": 400_000,
        "brings": {"scripts": 15, "shaders": 0, "models": 0, "sounds": 0}, "uses": ["network"], "licence": "Apache-2.0",
    }));
    let cars = card(json!({
        "name": "cars", "version": "1.2.3", "because": "racing", "by": "Skald", "official": true, "from": "skald",
        "bytes": 20_000, "brings": {}, "native": ["cars"], "licence": "Apache-2.0",
    }));
    let text = "racing 1.1.0 by Skald (official)\n  \
                  brings   15 scripts, 0 shaders, 0 models, 0.4 MB\n  \
                  also     cars 1.2.3 (switches on: cars)\n  \
                  uses     network\n  \
                  licence  Apache-2.0\n";
    assert_eq!(card::text(&[racing, cars]), text);
    let fog = card(json!({
        "name": "fog", "version": "0.4.0", "by": "", "official": false, "from": format!("git {GIT} v0.4.0"),
        "bytes": 900, "brings": {"sounds": 2}, "licence": "",
    }));
    let text = card::text(&[fog]);
    assert!(text.starts_with(&format!("fog 0.4.0 from {GIT} v0.4.0, not checked by Skald\n")), "{text}");
    assert!(text.contains("0 models, 2 sounds, 1 KB") && text.contains("nothing outside the game"), "{text}");
    assert!(text.contains("none given, so ask"), "{text}");
}
#[test]
fn a_blocked_version_does_not_come() {
    let mut b = racing("blocked");
    b.mark("racing", "blocked", "It steals saves");
    assert!(b.says("package.add", json!({"what": "racing"})).contains("It steals saves"));
}
