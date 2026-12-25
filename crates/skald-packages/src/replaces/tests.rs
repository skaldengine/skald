use crate::{Packages, scratch::Scratch};
use std::collections::BTreeMap;

fn load(place: &Scratch) -> Packages {
    let wanted = [("lamps".to_string(), crate::Wish::of("1").unwrap())].into();
    Packages::load(&place.0, &place.0.join("game"), &wanted).unwrap()
}
fn place(name: &str) -> Scratch {
    let place = Scratch::new(name);
    place.put("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n");
    place
}

#[test]
fn only_the_game_lets_a_package_replace_something_of_the_engine() {
    let place = place("replaces");
    let packs = load(&place);
    let e = packs.may_replace("effects", "smoke", "lamps").unwrap_err().to_string();
    assert!(e.contains("the package 'lamps' and the engine both have the effect 'smoke'"), "{e}");
    assert!(e.contains("write \"effects/smoke\" = \"lamps\" under [replaces] in game.toml"), "{e}");
    place.put("game/game.toml", "[replaces]\n\"effects/smoke\" = \"lamps\"\n\"options/sound.music\" = \"lights\"\n");
    assert!(packs.may_replace("effects", "smoke", "lamps").is_ok());
    assert!(packs.may_replace("effects", "fire", "lamps").is_err());
    assert!(packs.may_replace("options", "sound.music", "lamps").is_err());
    assert_eq!(packs.owner(&place.0.join("packages/lamps/effects/smoke.toml")), Some("lamps"));
    assert_eq!(packs.owner(&place.0.join("game/effects/smoke.toml")), None);
}
#[test]
fn what_moves_from_the_engine_into_a_package_belongs_to_it() {
    let packs = load(&place("replaces-moved"));
    for (kind, name, package) in [
        ("effects", "slash_sword", "effects"),
        ("words", "quest", "rpg"),
        ("words", "seen", "story"),
        ("parts", "offer", "rpg"),
    ] {
        assert!(packs.may_replace(kind, name, package).is_ok(), "{name}");
        assert!(packs.may_replace(kind, name, "lamps").is_err(), "{name}");
    }
    assert!(packs.may_replace("parts", "door", "rpg").is_err());
}
#[test]
fn lines_that_do_nothing_are_named() {
    let place = place("replaces-wrong");
    place.put("packages/lamps/net/goods.toml", "").put("packages/lamps/parts/door.luau", "");
    place.put("packages/lamps/input.toml", "[[action]]\nname = \"attack\"\n[[group]]\nname = \"world\"");
    let settings = "hide = [\"sound.voice\"]\n[defaults]\n\"sound.music\" = 5\n[presets.high]\n\"graphics.grass\" = 1";
    place.put("packages/lamps/settings.toml", settings);
    let packs = load(&place);
    let wrong = |key: &str, by: &str| {
        let all = BTreeMap::from([(key.to_string(), by.to_string())]);
        packs.misplaced(&all).join("\n")
    };
    for key in [
        "net/goods",
        "parts/door",
        "actions/attack",
        "groups/world",
        "options/sound.voice",
        "options/sound.music",
        "options/graphics.grass",
    ] {
        assert_eq!(wrong(key, "lamps"), "", "{key}");
    }
    for key in ["net/match", "effects/smoke", "options/sound.master", "words/has", "net/../../game"] {
        assert!(wrong(key, "lamps").contains("the package 'lamps' brings nothing with this name"), "{key}");
    }
    assert!(wrong("net/goods", "lights").contains("the game has no package 'lights'"));
    for key in ["goods", "models/lamp"] {
        assert!(wrong(key, "lamps").contains("put one of these before the name: net/, effects/, parts/"), "{key}");
    }
}
