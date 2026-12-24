use super::*;
#[test]
fn every_table_is_in_the_manual() {
    for k in KINDS {
        for p in k.parts.iter().filter(|p| !p.at.is_empty() && p.at != "env") {
            assert!(!super::super::words::table(p.at).is_empty(), "{}: {} is not in the manual", k.at, p.at);
        }
    }
}
#[test]
fn tables_are_found_by_their_name() {
    let at = |f: &str, key: &str| of(f).part(key).map_or("none", |p| p.at);
    assert_eq!(at("sound/a.toml", "bus.music"), "sound#bus.<name>");
    assert_eq!(at("sound/a.toml", "sound.step"), "sound#sound.<name>");
    assert_eq!(at("items.toml", "bread"), "quests#items.toml");
    assert_eq!(at("items.toml", ""), "none");
    assert_eq!(at("characters/a.toml", ""), "scene-format#characters");
    assert_eq!(at("numbers/a.toml", "x"), "none");
    assert_eq!((at("lands/a/b.toml", "volume"), at("scenes/a.toml", "")), ("land#volumes", "none"));
    assert_eq!((title("werte/a.toml"), title("game.toml")), ("Werte".into(), "Game".into()));
}
