mod support;

use skald_edit::{Project, actions::Args, begin::KINDS, json};
use support::Place;

const KEYS: &str = "# Keys of the game\n[[action]]\nname = \"jump\"   # the space bar\nkeys = [\"Space\"]\n\n[[action]]\nname = \"wave\"\nkeys = [\"KeyG\"]\n";

fn place(name: &str) -> (Place, Project) {
    let g = Place::new(
        name,
        &[("input.toml", KEYS), ("scenes/s.toml", "[camera]\nfov = 40\n\n[[object]]\nname = \"a\"\n")],
    );
    let p = Project::new(g.game());
    (g, p)
}
fn act(p: &mut Project, name: &str, args: skald_edit::Value) -> Result<skald_edit::Value, String> {
    p.act(name, &Args::from(args)).map(|a| json!(a)).map_err(|e| format!("{e:#}"))
}

#[test]
fn a_value_is_set_where_it_stands_and_the_rest_stays() {
    let (_g, mut p) = place("data_set");
    act(&mut p, "data.set", json!({"file": "input.toml", "key": "action.wave.keys", "value": ["KeyH"]})).unwrap();
    assert_eq!(p.text("input.toml").unwrap(), KEYS.replace("KeyG", "KeyH"));
    let read = act(&mut p, "data.get", json!({"file": "input.toml", "key": "action.1"})).unwrap();
    assert_eq!(read["value"], json!({"name": "wave", "keys": ["KeyH"]}));
    act(&mut p, "data.add", json!({"file": "input.toml", "key": "action", "with": {"name": "sit"}})).unwrap();
    act(&mut p, "data.unset", json!({"file": "input.toml", "key": "action.jump"})).unwrap();
    let left = act(&mut p, "data.get", json!({"file": "input.toml", "key": "action"})).unwrap();
    let names: Vec<_> = left["value"].as_array().unwrap().iter().map(|a| a["name"].clone()).collect();
    assert_eq!(names, ["wave", "sit"]);
    for _ in 0..3 {
        p.undo();
    }
    assert_eq!(p.text("input.toml").unwrap(), KEYS);
}
#[test]
fn tables_that_are_missing_are_made_and_mistakes_change_nothing() {
    let (_g, mut p) = place("data_new");
    act(&mut p, "data.set", json!({"file": "game.toml", "key": "build.icon", "value": "icon.png"})).unwrap();
    act(&mut p, "data.set", json!({"file": "facts.toml", "key": "gate.open", "value": false})).unwrap();
    act(&mut p, "data.set", json!({"file": "scenes/s.toml", "with": {"camera.fov": 55, "env.fog": 0.1}})).unwrap();
    let scene = act(&mut p, "data.get", json!({"file": "scenes/s.toml"})).unwrap()["value"].clone();
    assert_eq!((&scene["camera"]["fov"], &scene["env"]["fog"]), (&json!(55), &json!(0.1)));
    let before = p.text("game.toml");
    for (file, key, value, says) in [
        ("game.toml", "titel", json!("x"), "Nothing was changed"),
        ("game.toml", "fps", json!("many"), "Nothing was changed"),
        ("scenes/s.toml", "object.a.pos", json!([1, 0, 0]), "skald object"),
        ("scenes/r.toml", "camera.fov", json!(3), "r"),
        ("input.toml", "action.jmp.keys", json!(["KeyH"]), "Say its name"),
    ] {
        let error = act(&mut p, "data.set", json!({"file": file, "key": key, "value": value})).unwrap_err();
        assert!(error.contains(says), "{key}: {error}");
    }
    assert_eq!(p.text("game.toml"), before);
}
#[test]
fn every_kind_can_be_begun_once() {
    let (g, mut p) = place("data_begin");
    for kind in KINDS {
        let name = if *kind == "option" { "game.speech" } else { "mill" };
        let name = if *kind == "file" { "characters/mill" } else { name };
        let made =
            act(&mut p, "data.new", json!({"kind": kind, "name": name})).unwrap_or_else(|e| panic!("{kind}: {e}"));
        let file = made["file"].as_str().unwrap().to_string();
        assert!(!made["changed"].as_array().unwrap().is_empty() && made["undo"].is_string(), "{kind}: {made}");
        p.save().unwrap();
        let text = g.read(&file);
        assert!(!file.ends_with(".toml") || text.parse::<toml::Table>().is_ok(), "{kind}: {text}");
        assert!(act(&mut p, "data.new", json!({"kind": kind, "name": name})).is_err(), "{kind} twice");
    }
}
#[test]
fn a_script_is_written_as_a_whole() {
    let (g, mut p) = place("data_write");
    act(&mut p, "data.write", json!({"file": "scripts/s.luau", "text": "function start() end"})).unwrap();
    p.save().unwrap();
    assert_eq!(g.read("scripts/s.luau"), "function start() end\n");
    assert!(act(&mut p, "data.set", json!({"file": "scripts/s.luau", "key": "a", "value": 1})).is_err());
    p.undo();
    p.save().unwrap();
    assert!(!g.game().join("scripts/s.luau").exists());
}
