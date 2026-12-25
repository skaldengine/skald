use super::*;
use crate::{Wish, scratch::Scratch, source::Asked};

const LAMPS: &str = r#"
[lamps]
title = "Lamps"
page = "lamps"
[lamps.keys]
power = { default = 40, help = "Watts", range = [0, 100] }
mood = { default = "warm", choice = ["warm", "cold"] }
model = { type = "text", need = true }
[lamps.table.flicker]
speed = { default = 1.5 }
[lamps.list.step]
at = { type = "number", need = true }
[lamps.named.part]
on = { default = true }
"#;

fn package(name: &str) -> String {
    format!("name = \"{name}\"\nversion = \"1.0.0\"\n")
}
fn load(place: &Scratch, names: &[&str]) -> Packages {
    let asked = Asked::Listed { version: Wish::of("1").unwrap(), from: None };
    let wanted = names.iter().map(|n| (n.to_string(), asked.clone())).collect();
    Packages::load(&place.0, &place.0.join("game"), &wanted).unwrap()
}
fn wrong(text: &str) -> String {
    let place = Scratch::new("folders-wrong");
    place.put("packages/lamps/package.toml", package("lamps")).put("packages/lamps/folders.toml", text);
    load(&place, &["lamps"]).folders().1.join("\n")
}

#[test]
fn a_package_describes_its_folder() {
    let place = Scratch::new("folders");
    place.put("packages/lamps/package.toml", package("lamps")).put("packages/lamps/folders.toml", LAMPS);
    let packs = load(&place, &["lamps"]);
    let (all, wrong) = packs.folders();
    assert_eq!((all.len(), wrong), (1, vec![]));
    let form = &all[0];
    assert_eq!((form.dir.as_str(), form.title.as_str(), form.from.as_deref()), ("lamps", "Lamps", Some("lamps")));
    let key = |name: &str| form.top().keys.iter().find(|k| k.name == name).unwrap();
    assert_eq!((key("power").want, key("power").range), (Want::Number, Some([0.0, 100.0])));
    assert_eq!((key("mood").want, key("model").want, key("model").need), (Want::Choice, Want::Text, true));
    let labels: Vec<_> = form.below().iter().map(Part::label).collect();
    assert_eq!(labels, ["[flicker]", "[[step]]", "[part.*]"]);

    place.put("game/folders.toml", "[lamps]\ntitle = \"Mine\"\nopen = true");
    let (all, _) = packs.folders();
    assert_eq!((all.len(), all[0].title.as_str(), all[0].from.is_none(), all[0].open), (1, "Mine", true, true));
}
#[test]
fn two_packages_with_the_same_folder_are_named() {
    let place = Scratch::new("folders-both");
    for name in ["lamps", "lights"] {
        place.put(&format!("packages/{name}/package.toml"), package(name));
        place.put(&format!("packages/{name}/folders.toml"), LAMPS);
    }
    let packs = load(&place, &["lamps", "lights"]);
    let e = packs.clashes().join("\n");
    assert!(e.contains("'lamps' and 'lights' both bring the folder 'lamps' in folders.toml"), "{e}");
    place.put("game/folders.toml", "[lamps]");
    assert_eq!(packs.clashes(), Vec::<String>::new());
}
#[test]
fn mistakes_in_the_form_are_named() {
    for (text, says) in [
        ("[lamps]\ntitel = 1", "title"),
        ("[lamps.keys]\na = 1", "a is described by a table"),
        ("[lamps.keys]\na = {}", "write default"),
        ("[lamps.keys]\na = { type = \"nummer\" }", "Possible: number, text"),
        ("[lamps.keys]\na = { type = \"number\", default = \"x\" }", "has to be a number"),
        ("[lamps.keys]\na = { default = \"x\", choice = [\"y\"] }", "not in its choice"),
        ("[lamps.keys]\na = { default = \"x\", range = [0, 1] }", "only a number"),
        ("[lamps.keys]\na = { default = 1 }\n[lamps.table.a]", "described twice"),
        ("[scenes]", "belongs to the engine"),
        ("['../lamps']", "only a-z"),
    ] {
        let e = wrong(text);
        assert!(e.contains("folders.toml") && e.contains(says), "{text}: {e}");
    }
}
#[test]
fn the_same_text_action_and_option_in_two_packages_are_named() {
    let place = Scratch::new("folders-names");
    for name in ["lamps", "lights"] {
        place.put(&format!("packages/{name}/package.toml"), package(name));
        place.put(&format!("packages/{name}/texts/en.toml"), "[lamp]\non = \"On\"");
        place.put(&format!("packages/{name}/input.toml"), "[[action]]\nname = \"lamp\"");
        place.put(&format!("packages/{name}/settings.toml"), "[[option]]\nkey = \"lamp.glow\"");
        place.put(&format!("packages/{name}/effects/glow.toml"), "");
    }
    let packs = load(&place, &["lamps", "lights"]);
    let e = packs.clashes().join("\n");
    for what in ["text 'lamp.on'", "action 'lamp'", "option 'lamp.glow'", "effect 'glow'"] {
        assert!(e.contains(&format!("'lamps' and 'lights' both bring the {what}")), "{what}: {e}");
    }
    place.put("game/texts/en.toml", "[lamp]\non = \"Light\"").put("game/effects/glow.toml", "");
    place.put("game/input.toml", "[[action]]\nname = \"lamp\"");
    place.put("game/settings.toml", "[[option]]\nkey = \"lamp.glow\"");
    assert_eq!(packs.clashes(), Vec::<String>::new());
}
