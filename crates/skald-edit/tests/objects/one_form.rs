use crate::{game, seen};
use serde_json::{Value, json};
use skald_edit::{Item, Project, ThingKind};

const ENV: &str = "[env]\nfog = 1\n";
const NEW: &str = "[env]\nfog = 1\n\n[[object]]\nname = \"box\"\nmodel = \"crate\"\n";
const OLD: &str = "[env]\nfog = 1\n\n[[entity]]\nname = \"box\"\nmodel = \"crate\"\n";
const ROOT: &str = "[root]\nmodel = \"house\"\n";
const FILES: [(&str, &str); 3] = [("scenes/new.toml", NEW), ("scenes/old.toml", OLD), ("prefabs/house.toml", ROOT)];

fn refused(p: &mut Project, file: &str, f: impl FnOnce(&mut Project) -> anyhow::Result<()>) -> String {
    let before = p.text(file).unwrap();
    let error = f(p).expect_err("this would mix both forms");
    assert_eq!(p.text(file).unwrap(), before);
    format!("{error:#}")
}

#[test]
fn a_file_of_objects_never_gets_a_table_of_the_old_form() {
    let (_place, mut p) = game("one_form", &FILES);
    p.open_scene("new").unwrap();
    p.open("prefabs/house.toml").unwrap();
    for file in ["scenes/new.toml", "prefabs/house.toml"] {
        for key in ["entity", "prefab", "light", "vehicle"] {
            let told = refused(&mut p, file, |p| p.insert(file, None, &format!("[[{key}]]\nname = \"a\"\n")).map(drop));
            assert!(told.starts_with(&format!("{file} is made of objects")) && told.contains(key), "{told}");
        }
        refused(&mut p, file, |p| p.add(file, ThingKind::Vehicle, json!({"body": "box"}), None).map(drop));
        let text = p.text(file).unwrap() + "\n[[light]]\npower = 3\n";
        refused(&mut p, file, |p| p.set_text(file, &text));
        p.add(file, ThingKind::Mist, json!({"size": [1, 1, 1]}), None).unwrap();
    }
}

#[test]
fn a_file_of_the_old_form_never_gets_an_object() {
    let (_place, mut p) = game("one_form_old", &FILES);
    p.open_scene("old").unwrap();
    p.open_scene("new").unwrap();
    let old = "scenes/old.toml";
    let told = refused(&mut p, old, |p| p.insert(old, None, "[[object]]\nname = \"a\"\n").map(drop));
    assert!(told.contains("Run: skald upgrade --objects"), "{told}");
    let lamp = p.add(old, ThingKind::Light, json!({"power": 3}), None).unwrap();
    refused(&mut p, "scenes/new.toml", |p| p.move_to(&[lamp], "scenes/new.toml", None));
    assert!(p.text(old).unwrap().contains("[[light]]"), "what cannot move stays where it was");
}

#[test]
fn a_text_may_turn_a_file_into_objects_or_repair_a_mixed_one() {
    let mixed = format!("{NEW}\n[[light]]\npower = 3\n");
    let (_place, mut p) = game("one_form_text", &[("scenes/old.toml", OLD), ("scenes/mixed.toml", &mixed)]);
    p.open_scene("old").unwrap();
    p.open_scene("mixed").unwrap();
    p.set_text("scenes/old.toml", NEW).unwrap();
    p.set_text("scenes/mixed.toml", &mixed.replace("fog = 1", "fog = 2")).unwrap();
    p.set_text("scenes/mixed.toml", NEW).unwrap();
}

#[test]
fn what_is_added_in_the_words_of_the_old_form_becomes_an_object() {
    let (place, mut p) = game("one_form_add", &FILES);
    p.open_scene("new").unwrap();
    let file = "scenes/new.toml";
    let mut add = |kind: &str, values: Value| {
        let id = p.add(file, ThingKind::from_key(kind).unwrap(), values, None).unwrap();
        p.source(id).unwrap().trim().to_string()
    };
    let lamp = add("light", json!({"pos": [1, 2, 3], "power": 12, "kind": "spot"}));
    for part in ["[[object]]\nname = \"light\"\n", "\npos = [1, 2, 3]", "\nlight = {", "kind = \"spot\"", "power = 12"]
    {
        assert!(lamp.contains(part), "{part} is missing in {lamp}");
    }
    assert!(add("light", json!({"pos": [0, 4, 0]})).contains("name = \"light_2\""));
    let low = add("light", json!({"power": 5}));
    assert!(low.contains("pos = [0, 1, 0]"), "{low}");
    let ball = add("entity", json!({"model": "a/ball", "mass": 3, "collider": {"shape": "sphere", "drag": 2}}));
    assert!(ball.contains("name = \"ball\"") && ball.contains("mass = 3") && ball.contains("drag = 2"), "{ball}");
    assert!(!ball.contains("\nmass"), "{ball}");
    let fire = add("entity", json!({"name": "camp", "fire": {}}));
    assert!(fire.contains("name = \"camp\"") && fire.contains("fire"), "{fire}");
    let house = add("prefab", json!({"prefab": "house", "pos": [5, 0, 0]}));
    assert!(house.contains("name = \"house\"\nprefab = \"house\""), "{house}");
    p.save().unwrap();
    let mut all: Vec<String> = seen(&place, &p, "new").into_iter().map(|(path, _)| path).collect();
    all.sort();
    assert_eq!(all, ["ball", "box", "camp", "house", "light", "light_2", "light_3"]);
    (0..6).for_each(|_| drop(p.undo()));
    assert_eq!(p.text(file).unwrap(), NEW);
}

#[test]
fn the_first_thing_of_an_empty_scene_is_an_object() {
    let rows = |more: &str| format!("{ENV}\n[[place]]\nmodel = \"rock\"\n{more}rows = \"1 0 0\"\n");
    let files = [
        ("scenes/empty.toml", ENV.to_string()),
        ("scenes/rows.toml", rows("")),
        ("scenes/before.toml", rows("parts.spin = { speed = 3 }\n")),
        ("prefabs/bare.toml", String::new()),
    ];
    let (_place, mut p) = game("one_form_first", &files.each_ref().map(|(file, text)| (*file, text.as_str())));
    ["empty", "rows", "before"].into_iter().for_each(|scene| p.open_scene(scene).unwrap());
    p.open("prefabs/bare.toml").unwrap();
    for (file, word) in files.iter().map(|f| f.0).zip(["object", "object", "light", "object"]) {
        let lamp = p.add(file, ThingKind::Light, json!({"power": 3}), None).unwrap();
        assert!(p.source(lamp).unwrap().trim().starts_with(&format!("[[{word}]]")), "{file}");
        assert_eq!(p.has_objects(file), word == "object", "{file}");
    }
}

#[test]
fn a_row_of_a_place_becomes_an_object_and_an_object_gets_no_group() {
    let rows = "\n[[place]]\nmodel = \"rock\"\nrows = \"\"\"\n1 0 0\n2 0 0\n\"\"\"\n";
    let (place, mut p) = game("one_form_row", &[("scenes/s.toml", &format!("{NEW}{rows}"))]);
    p.open_scene("s").unwrap();
    let place_of_rocks = p.list("scenes/s.toml").into_iter().find(|i| i.key == "place").unwrap().id;
    let row = p.rows(place_of_rocks)[1];
    let rock = p.detach(Item::row(place_of_rocks, row)).unwrap();
    assert_eq!((p.get(rock, "name"), p.get(rock, "pos")), (Some(json!("rock")), Some(json!([2, 0, 0]))));
    assert_eq!(p.rows(place_of_rocks).len(), 1);
    p.save().unwrap();
    assert!(seen(&place, &p, "s").iter().any(|(path, _)| path == "rock"));
    let told = refused(&mut p, "scenes/s.toml", |p| p.set_group(&[rock], "stones"));
    assert!(told.contains("skald object move"), "{told}");
    let told = refused(&mut p, "scenes/s.toml", |p| p.make_prefab(&[rock], "stone", None).map(drop));
    assert!(told.contains("skald prefab make"), "{told}");
}
