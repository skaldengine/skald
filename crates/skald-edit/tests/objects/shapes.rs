use crate::{Place, act, bytes, fails, game, paths, trip, value};
use serde_json::json;

const YARD: &str = "[env]\nfog = 1\n\n[[object]]\nname = \"yard\"\npos = [1, 0, 0]\n";
const KINDS: [&str; 6] = ["cube", "sphere", "cylinder", "capsule", "plane", "ramp"];

fn made(place: &Place) -> Vec<String> {
    let all = bytes(place).into_keys();
    all.filter(|f| f.starts_with("models/") || f.starts_with("textures/") || f == "materials.toml").collect()
}

#[test]
fn a_dry_run_writes_no_model() {
    let (place, mut p) = game("shape_dry", &[("scenes/s.toml", YARD)]);
    for kind in KINDS {
        let said = act(&mut p, "object.shape", json!({"kind": kind, "scene": "s", "dry": true}));
        assert_eq!(said.more["path"], json!(kind));
    }
    p.save().unwrap();
    assert!(made(&place).is_empty(), "{:?}", made(&place));
    assert_eq!(place.read("scenes/s.toml"), YARD);
}

#[test]
fn every_shape_comes_with_its_model_a_material_and_a_collider() {
    let (place, mut p) = game("shape_all", &[("scenes/s.toml", YARD)]);
    for kind in KINDS {
        act(&mut p, "object.shape", json!({"kind": kind, "scene": "s", "with": {"pos": [0, 0, 4]}}));
        assert_eq!(value(&mut p, kind, "pos"), json!([0, 0, 4]));
    }
    p.save().unwrap();
    assert_eq!(paths(&mut p, json!({"scene": "s"}))[1..], KINDS);
    let shape = |p: &mut _, what: &str| value(p, what, "collider.shape");
    assert_eq!(shape(&mut p, "ramp"), json!("hull"));
    assert_eq!(shape(&mut p, "capsule"), json!("capsule"));
    let files = made(&place);
    for model in ["box", "sphere", "cylinder", "capsule", "plane", "ramp"] {
        assert!(files.contains(&format!("models/block_{model}.skraw")), "{model}: {files:?}");
    }
    assert!(files.contains(&"textures/block_base.png".to_string()), "{files:?}");
    let materials = place.read("materials.toml");
    assert_eq!(materials.matches("[block]").count(), 1, "{materials}");
}

#[test]
fn a_shape_gets_a_free_name_a_parent_and_goes_away_with_undo() {
    let (place, mut p) = game("shape_trip", &[("scenes/s.toml", YARD)]);
    act(&mut p, "object.shape", json!({"kind": "cube", "scene": "s"}));
    p.undo();
    p.save().unwrap();
    let args = json!({"kind": "cube", "scene": "s", "with": {"scale": [3, 1, 1]}});
    let first = trip(&place, &mut p, "object.shape", args.clone());
    assert_eq!((first.more["path"].clone(), first.undo.as_deref()), (json!("cube"), Some("Add cube")));
    assert_eq!(trip(&place, &mut p, "object.shape", args).more["path"], json!("cube_2"));
    let below = json!({"kind": "cube", "parent": "yard", "scene": "s"});
    assert_eq!(trip(&place, &mut p, "object.shape", below).more["path"], json!("yard/cube"));
    let named = json!({"kind": "ramp", "parent": "yard", "name": "way", "scene": "s"});
    assert_eq!(trip(&place, &mut p, "object.shape", named).more["path"], json!("yard/way"));
    let wrong = fails(&mut p, "object.shape", json!({"kind": "ball", "scene": "s"}));
    assert!(wrong.contains("sphere"), "{wrong}");
}

#[test]
fn a_material_of_this_name_stays_as_it_is() {
    let own = "[block]\na = { set = \"brick\" }\n";
    let (place, mut p) = game("shape_own", &[("scenes/s.toml", YARD), ("materials.toml", own)]);
    act(&mut p, "object.shape", json!({"kind": "plane", "scene": "s"}));
    p.save().unwrap();
    assert_eq!(place.read("materials.toml"), own);
}
