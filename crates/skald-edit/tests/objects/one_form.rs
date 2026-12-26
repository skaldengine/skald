use crate::game;
use serde_json::json;
use skald_edit::{Project, ThingKind};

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
            let kind = ThingKind::from_key(key).unwrap();
            let told = refused(&mut p, file, |p| p.insert(file, None, &format!("[[{key}]]\nname = \"a\"\n")).map(drop));
            assert!(told.starts_with(&format!("{file} is made of objects")) && told.contains(key), "{told}");
            refused(&mut p, file, |p| p.add(file, kind, json!({"name": "a"}), None).map(drop));
        }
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
