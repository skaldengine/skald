use crate::{act, bytes, fails, game, paths, street, texts, trip};
use serde_json::{Value, json};
use skald_edit::Project;

const ODD: &str = concat!(
    "# Straße im Süden\nheight = \"\" # flat\n\n[env]\nfog = 0.01\n\n",
    "# ------ Autos\n\n",
    "# das gelbe\n[[object]]   # Taxi\nname   =   'taxi'\nprefab = \"car\"\npos = [4, 0,\n\t-12, # hinten\n]\n",
    "set.\"lamp_l\".light.power = 90 # dunkler\nset.lamp_r = { light = { power = 80 , range=5 } }\n\n",
    "[[object]]\n\tname = \"taxi/flügel\"\n\tmodel = \"flag\"\n\t# über dem Dach\n\tpos = [0, 1.4, 0]\n",
    "\t[object.light]\n\tpower = 3\n\t# warm\n\tcolor = [1, 0.8, 0.5]\n\n\n",
    "[[object]]\nname = \"mühle\"\nmodel = \"mill\"\nrot = 30\nlight.power = 2\ntags = [\n  \"holz\", # old\n  \"groß\",\n]\n",
    "light.range = 7\n# ganz below",
);

fn forms() -> Vec<(&'static str, String)> {
    let mixed = ODD.replacen('\n', "\r\n", 9);
    vec![
        ("plain", format!("{ODD}\n")),
        ("open", ODD.into()),
        ("crlf", format!("{ODD}\n").replace('\n', "\r\n")),
        ("open_crlf", ODD.replace('\n', "\r\n")),
        ("mixed", mixed),
        ("bom", format!("\u{feff}{}", ODD.replace('\n', "\r\n"))),
        ("blank", format!("\n\n{ODD}\n\n\n")),
    ]
}
fn odd(name: &str, text: &str) -> (crate::support::Place, Project) {
    let car = crate::example("game/prefabs/car.toml").replace('\n', "\r\n");
    game(name, &[("scenes/s.toml", text), ("prefabs/car.toml", &car)])
}
fn commands() -> Vec<(&'static str, Value)> {
    vec![
        ("object.set", json!({"what": "taxi", "key": "pos", "value": [1, 2, 3]})),
        ("object.set", json!({"what": "taxi", "key": "pos.1", "value": 0.5})),
        ("object.set", json!({"what": "taxi/lamp_l", "key": "light.power", "value": 12})),
        ("object.set", json!({"what": "taxi/lamp_r", "key": "light.kind", "value": "point"})),
        ("object.set", json!({"what": "taxi/lamp_r", "key": "light.power", "value": 160})),
        ("object.set", json!({"what": "taxi/wheel_fl", "with": {"glow": 2, "wheel.radius": "*2"}})),
        ("object.set", json!({"what": "mühle", "with": {"light.power": 5, "light.kind": "spot", "scale": 2}})),
        ("object.set", json!({"what": "mühle", "key": "tags.1", "value": "klein"})),
        ("object.set", json!({"what": "mühle", "key": "rot", "value": 0})),
        ("object.set", json!({"what": "taxi/flügel", "key": "light.color.2", "value": "+0.25"})),
        ("object.set", json!({"what": "taxi/flügel", "key": "light", "value": false})),
        ("object.set", json!({"what": "has:light", "key": "light.power", "value": "*2"})),
        ("object.add", json!({"parent": "taxi", "name": "Fähnchen", "with": {"model": "flag", "pos": [0, 2, 0]}})),
        ("object.add", json!({"parent": "taxi/lamp_l", "with": {"light": {"range": 3, "power": 1}}})),
        ("object.add", json!({"name": "bus", "prefab": "car", "before": "mühle"})),
        ("object.add", json!({"with": {"model": "crate"}})),
        ("object.add", json!({"name": "barrel", "after": "taxi"})),
        ("object.move", json!({"what": "mühle", "to": "taxi"})),
        ("object.move", json!({"what": "taxi/flügel", "root": true})),
        ("object.move", json!({"what": "taxi", "after": "mühle"})),
        ("object.move", json!({"what": "mühle", "before": "taxi"})),
        ("object.move", json!({"what": "taxi", "file": "autos"})),
        ("object.unset", json!({"what": "taxi/lamp_r", "key": "light"})),
        ("object.unset", json!({"what": "mühle", "key": "tags"})),
        ("object.rename", json!({"what": "taxi", "name": "böse Kutsche"})),
        ("object.rename", json!({"what": "taxi/flügel", "name": "fahne"})),
        ("object.copy", json!({"what": "taxi", "count": 3, "step": [2, 0, 0.5]})),
        ("object.copy", json!({"what": ["mühle", "taxi/flügel"], "to": "taxi/lamp_l"})),
        ("object.group", json!({"what": ["mühle", "taxi"], "name": "yard"})),
        ("object.delete", json!({"what": "taxi"})),
        ("object.delete", json!({"what": "mühle"})),
        ("object.delete", json!({"what": ["taxi/lamp_l", "taxi/driver_cam", "taxi/flügel"]})),
        ("object.keep", json!({"what": "taxi/flügel", "with": {"pos": [1, 1, 1], "rot": [9, 0, 0]}})),
        ("component.add", json!({"what": "mühle", "name": "body", "with": {"mass": 5, "fast": true}})),
        ("component.remove", json!({"what": "has:light", "name": "light"})),
        ("component.remove", json!({"what": "taxi", "name": "driver"})),
        ("component.new", json!({"name": "gate"})),
        ("prefab.make", json!({"what": "taxi", "name": "cab"})),
        ("prefab.make", json!({"what": "mühle", "name": "build/mill"})),
        ("prefab.make", json!({"what": "taxi/flügel", "name": "wing"})),
        ("prefab.variant", json!({"prefab": "car", "name": "van"})),
        ("prefab.apply", json!({"what": "taxi"})),
        ("prefab.apply", json!({"what": "taxi/lamp_r", "key": "light.range"})),
        ("prefab.revert", json!({"what": "taxi"})),
        ("prefab.revert", json!({"what": "taxi/lamp_r", "key": "light"})),
        ("prefab.unpack", json!({"what": "taxi"})),
        ("prefab.unpack", json!({"what": "taxi", "all": true})),
        ("scene.format", json!({"name": "s"})),
        ("scene.split", json!({"name": "s", "lines": 5})),
    ]
}

#[test]
fn every_command_goes_there_and_back_in_every_file() {
    let mut wrong = vec![];
    for (form, text) in forms() {
        for (nr, (name, args)) in commands().into_iter().enumerate() {
            let told = format!("{form} {nr} {name} {args}");
            if let Err(why) = std::panic::catch_unwind(|| there_and_back(form, &text, name, &args)) {
                let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
                wrong.push(format!("{told}\n{why}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} commands go wrong:\n{}", wrong.len(), wrong.join("\n\n"));
}
fn there_and_back(form: &str, text: &str, name: &str, args: &Value) {
    let (place, mut p) = odd("trips", text);
    p.open_scene("s").unwrap();
    let before = bytes(&place);
    let answer = trip(&place, &mut p, name, args.clone());
    assert!(!answer.changed.is_empty(), "nothing changed: {answer:?}");
    assert!(answer.warnings.is_empty(), "warnings: {:?}", answer.warnings);
    for (file, new) in bytes(&place) {
        let (new, old) = (String::from_utf8(new).unwrap(), before.get(&file));
        let old = old.map(|o| String::from_utf8(o.clone()).unwrap()).unwrap_or_default();
        let windows = |t: &str| t.matches('\n').count() == t.matches("\r\n").count();
        if !old.is_empty() && form != "mixed" {
            assert_eq!(windows(&new), windows(&old), "line ends of {file}");
        }
        assert_eq!(new.starts_with('\u{feff}'), old.starts_with('\u{feff}'), "{file}");
    }
}

#[test]
fn line_ends_never_double_when_the_rest_of_a_mixed_file_goes() {
    let mixed = "[[object]]\r\nname = \"one\"\r\n\r\n[[object]]\nname = \"two\"\n";
    let (place, mut p) = game("mixed", &[("scenes/s.toml", mixed)]);
    p.open_scene("s").unwrap();
    trip(&place, &mut p, "object.delete", json!({"what": "two"}));
    assert!(p.refresh().unwrap().files.is_empty());
    place.write("scenes/s.toml", "[[object]]\r\nname = \"one\"\r\nglow = 2\r\n");
    assert_eq!(p.refresh().unwrap().files, ["scenes/s.toml"]);
    for _ in 0..2 {
        p.undo().unwrap();
        p.save().unwrap();
        assert!(!place.read("scenes/s.toml").contains("\r\r"), "{:?}", place.read("scenes/s.toml"));
    }
    assert_eq!(place.read("scenes/s.toml").replace("\r\n", "\n"), mixed.replace("\r\n", "\n"));
}

#[test]
fn many_steps_come_back_one_by_one() {
    let (place, mut p) = odd("steps", ODD);
    p.open_scene("s").unwrap();
    let before = bytes(&place);
    let all = [
        ("object.move", json!({"what": "mühle", "to": "taxi"})),
        ("object.set", json!({"what": "taxi/mühle", "key": "light.power", "value": 9})),
        ("object.add", json!({"parent": "taxi/mühle", "name": "rad", "with": {"wheel": true}})),
        ("object.move", json!({"what": "taxi/mühle", "root": true, "keep": "local"})),
        ("object.move", json!({"what": "taxi", "file": "autos"})),
    ];
    let count = all.len();
    for (name, args) in all {
        act(&mut p, name, args);
    }
    assert_eq!(p.steps().1, count);
    p.save().unwrap();
    assert!(place.read("scenes/s/autos.toml").contains("taxi/flügel"));
    act(&mut p, "edit.undo", json!({"count": count}));
    p.save().unwrap();
    assert!(bytes(&place) == before);
}

#[test]
fn an_error_leaves_everything_as_it_was() {
    let (place, mut p) = street("errors");
    p.open_scene("street").unwrap();
    let before = bytes(&place);
    let wrong = [
        ("object.set", json!({"what": "taxy", "key": "glow", "value": 1}), "did you mean 'taxi'?"),
        ("object.set", json!({"what": "taxi", "key": "glwo", "value": 1}), "did you mean 'glow'?"),
        ("object.set", json!({"what": "taxi", "key": "driver.sped", "value": 1}), "did you mean 'speed'?"),
        (
            "object.set",
            json!({"what": "taxi", "key": "driver.speed", "value": "fast"}),
            "driver.speed has to be a number",
        ),
        ("object.set", json!({"what": "taxi", "with": {"glow": 2, "scale": "big"}}), "scale has to be a number"),
        ("object.set", json!({"what": "taxi/flag", "key": "light.power", "value": 1}), "skald component add"),
        ("object.set", json!({"what": "taxi", "key": "name", "value": "bus"}), "skald object rename"),
        ("object.add", json!({"name": "taxi"}), "there is already an object 'taxi'"),
        ("object.add", json!({"name": "bus/lamp"}), "there is no object 'bus'"),
        ("object.add", json!({"name": "bus", "prefab": "cart"}), "did you mean 'car'?"),
        ("object.add", json!({"parent": "crate#1", "name": "lid"}), "has no name"),
        ("object.move", json!({"what": "taxi", "to": "taxi/lamp_l"}), "cannot stand below itself"),
        ("object.move", json!({"what": "taxi/lamp_l", "root": true}), "comes from the prefab of 'taxi'"),
        ("object.move", json!({"what": "taxi/flag"}), "say where to"),
        ("object.move", json!({"what": "patrol", "before": "taxi/lamp_l"}), "comes from a prefab"),
        ("object.get", json!({"what": "lamp_l"}), "can be taxi/lamp_l, patrol/lamp_l"),
    ];
    for (name, args, says) in wrong {
        let error = fails(&mut p, name, args.clone());
        assert!(error.contains(says), "{name} {args}: {error}");
    }
    assert!(texts(&p).is_empty() && p.steps().1 == 0 && bytes(&place) == before);
}

#[test]
fn a_child_without_a_parent_is_repaired() {
    let scene = "[[object]]\nname = \"taxi\"\n\n[[object]]\nname = \"car/flag\"\npos = [0, 1.4, 0]\n\n[[object]]\nname = \"car/flag/tip\"\n";
    let (place, mut p) = game("repair", &[("scenes/s.toml", scene)]);
    let list = act(&mut p, "object.list", json!({"scene": "s"})).more["objects"].clone();
    assert_eq!((&list[1]["path"], &list[1]["lost"]), (&json!("car/flag"), &json!(true)));
    let still = act(&mut p, "object.set", json!({"what": "taxi", "key": "tags", "value": ["cab"], "dry": true}));
    assert!(still.warnings[0].contains("'car/flag' has no parent"), "{:?}", still.warnings);
    let answer = trip(&place, &mut p, "object.move", json!({"what": "scenes/s.toml:4", "to": "taxi"}));
    assert_eq!(answer.more["path"], json!("taxi/flag"));
    assert_eq!(place.read("scenes/s.toml"), scene.replace("car/", "taxi/"));
    assert_eq!(paths(&mut p, json!({})), ["taxi", "taxi/flag", "taxi/flag/tip"]);
    assert!(act(&mut p, "object.set", json!({"what": "taxi", "key": "tags", "value": "cab"})).warnings.is_empty());
}
