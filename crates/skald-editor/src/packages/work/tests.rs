use super::*;
use std::path::Path;

#[test]
fn an_order_becomes_a_line_of_the_command() {
    let game = Path::new("/work/village");
    let args = |o: Order| o.args().join(" ");
    assert_eq!(args(Order::search(" street  lamp ")), "package search -- street lamp");
    assert_eq!(args(Order::search("")), "package search");
    assert_eq!(args(Order::all("update").with("--yes")), "package update --yes");
    let git = "https://github.com/mira/fog";
    assert_eq!(args(Order::from(game, git, " v0.4.0 ")), format!("package add --tag v0.4.0 -- {git}"));
    assert_eq!(args(Order::from(game, "racing@1.1", "v1")), "package add -- racing@1.1");
    assert_eq!(args(Order::all("upgrade").with("--packages")), "upgrade --packages");
    let folder = Order::from(game, "../my tools", "");
    assert_eq!(Path::new(&folder.names[0]), game.join("../my tools"));
    assert_eq!(folder.doing(), "Taking my tools into the game");
}
#[test]
fn an_answer_says_what_happened() {
    let out = r#"{
        "changed": [
            {"file": "game.toml", "key": "packages.racing", "new": "1.1", "old": null},
            {"file": "packages.lock", "key": "cars", "new": "1.3.0", "old": "1.2.3"}
        ],
        "read": "/x/README.md", "undo": "Add racing", "warnings": ["look at scenes/a.toml:3"]
    }"#;
    let told = |out: &str| answer(true, out, "Creating …").unwrap();
    let ended = good(&Order::new("add", "racing"), told(out));
    assert_eq!((ended.text.as_str(), ended.read.as_str()), ("racing is in the game", "/x/README.md"));
    assert_eq!(ended.lines[0].place.as_deref(), Some("scenes/a.toml:3"));
    let ended = good(&Order::all("update"), told(out));
    assert_eq!(ended.lines[0].text, "cars: 1.3.0 instead of 1.2.3");
    assert_eq!(good(&Order::all("update"), told(r#"{"changed": []}"#)).text, "There is nothing newer that fits");
    let ask = told(
        r#"{"changed": [], "ask": [{"name": "fog", "version": "0.4.0", "official": false,
        "from": "git https://x/fog v0.4.0", "brings": {"scripts": 2}, "bytes": 900, "licence": "MIT"}]}"#,
    );
    assert_eq!((ask.ask[0].name.as_str(), ask.ask[0].brings["scripts"]), ("fog", 2));
}
#[test]
fn an_upgrade_says_what_is_left_to_do() {
    let out = r#"{"changed": ["game.toml", "scripts/start.luau"], "added": ["platformer"], "old_files": "/x/cache",
        "look_at": [{"file": "scripts/start.luau", "line": 7, "why": "this word may mean something else"}]}"#;
    let ended = good(&Order::all("upgrade"), answer(true, out, "").unwrap());
    assert_eq!(ended.text, "The game is up to date, only a few places need you");
    let lines: Vec<_> = ended.lines.iter().map(|l| l.text.as_str()).collect();
    let place = "scripts/start.luau:7: this word may mean something else";
    assert_eq!(lines, ["Added: the package platformer", place, "As it was before: /x/cache"]);
    assert_eq!(ended.lines[1].place.as_deref(), Some("scripts/start.luau:7"));
    let ended = good(&Order::all("upgrade"), answer(true, r#"{"changed": [], "look_at": []}"#, "").unwrap());
    assert_eq!((ended.text.as_str(), ended.lines.len()), ("The game is up to date", 0));
}
#[test]
fn a_package_in_use_says_where_and_can_still_go() {
    let err =
        "Error: the game still uses racing: scenes/a.toml:4, scripts/b.luau:2. Change that first, or say --anyway";
    let why = answer::<Told>(false, err, err).err().unwrap();
    let ended = wrong(Order::new("remove", "racing"), &why);
    assert_eq!(ended.text, "The game still uses racing. Change these places first");
    let places: Vec<_> = ended.lines.iter().filter_map(|l| l.place.as_deref()).collect();
    assert_eq!(places, ["scenes/a.toml:4", "scripts/b.luau:2"]);
    assert_eq!(ended.still.unwrap().args(), ["package", "remove", "--anyway", "--", "racing"]);
    assert_eq!(answer::<Told>(false, "", " ").err().unwrap(), "It ended without a reason");
}
#[test]
fn after_an_order_the_window_waits_for_a_list_that_began_later() {
    let mut all = Packages { behind: true, ..Packages::default() };
    all.looked(Ok(Told::default()));
    assert!(all.is_behind(), "this list was asked for before the order was done");
    all.stand = Some([None; 4]);
    all.looked(Ok(Told::default()));
    assert!(!all.is_behind());
}
