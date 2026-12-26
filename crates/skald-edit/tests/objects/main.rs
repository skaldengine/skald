mod arrange;
mod merge;
mod one_form;
mod order;
mod prefabs;
mod rest;
mod shapes;
#[path = "../support/mod.rs"]
mod support;
mod trips;
mod values;
mod view;

use serde_json::{Value, json};
use skald_core::{
    scene::object::{Owner, read},
    script::declared,
};
use skald_edit::{Project, actions::Answer};
use std::{collections::BTreeMap, path::PathBuf};
use support::Place;

pub const DRIVER: &str = include_str!("../../../skald-scene/tests/objects/game/scripts/components/driver.luau");

pub fn example(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../skald-scene/tests/objects").join(file);
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}
pub fn project(place: &Place) -> Project {
    let mut p = Project::new(place.game());
    p.components.add(declared("driver", Owner::Game, "scripts/components/driver.luau", DRIVER).unwrap()).unwrap();
    p
}
pub fn game(name: &str, files: &[(&str, &str)]) -> (Place, Project) {
    let place = Place::new(&format!("objects_{name}"), files);
    let p = project(&place);
    (place, p)
}
pub fn street(name: &str) -> (Place, Project) {
    let files =
        ["prefabs/car", "prefabs/house", "prefabs/lantern", "prefabs/police", "scenes/street", "scenes/village"];
    let files: Vec<(String, String)> =
        files.iter().map(|f| (format!("{f}.toml"), example(&format!("game/{f}.toml")))).collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (f.as_str(), t.as_str())).collect();
    game(name, &files)
}
pub fn act(p: &mut Project, name: &str, args: Value) -> Answer {
    p.act(name, &args.clone().into()).unwrap_or_else(|e| panic!("{name} {args}: {e:#}"))
}
pub fn fails(p: &mut Project, name: &str, args: Value) -> String {
    let before = texts(p);
    let error = p.act(name, &args.clone().into()).map(|a| panic!("{name} {args}: {a:?}")).unwrap_err();
    assert_eq!(texts(p), before, "{name} {args}");
    format!("{error:#}")
}
pub fn texts(p: &Project) -> BTreeMap<String, String> {
    let open: Vec<String> = p.files().map(String::from).collect();
    open.into_iter().filter(|f| p.unsaved_files().contains(f)).map(|f| (f.clone(), p.text(&f).unwrap())).collect()
}
pub fn bytes(place: &Place) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut open = vec![place.game()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()) {
            if entry.is_dir() {
                open.push(entry);
            } else {
                let name = entry.strip_prefix(place.game()).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(name, std::fs::read(&entry).unwrap());
            }
        }
    }
    out
}
pub fn trip(place: &Place, p: &mut Project, name: &str, args: Value) -> Answer {
    let told = format!("{name} {args}");
    p.save().unwrap();
    let (disk, steps) = (bytes(place), p.steps().1);
    let mut dry = args.clone();
    dry["dry"] = json!(true);
    let planned = act(p, name, dry);
    assert!(texts(p).is_empty() && p.steps().1 == steps, "{told}: dry left something behind");
    let answer = act(p, name, args);
    assert_eq!(json!(answer), json!(planned), "{told}: dry said something else");
    p.save().unwrap();
    let after = bytes(place);
    assert_eq!(after == disk, answer.changed.is_empty(), "{told}: {:?}", answer.changed);
    if answer.changed.is_empty() {
        return answer;
    }
    assert!(answer.undo.is_some(), "{told}");
    p.undo();
    p.save().unwrap();
    let back = bytes(place);
    for (file, old) in &disk {
        let new = back.get(file).map(|b| String::from_utf8_lossy(b).into_owned());
        assert_eq!(new.as_deref(), Some(&*String::from_utf8_lossy(old)), "{told}: {file} is not as before");
    }
    assert_eq!(back.len(), disk.len(), "{told}");
    p.redo();
    p.save().unwrap();
    assert!(bytes(place) == after, "{told}: doing it again gives something else");
    answer
}
pub fn seen(place: &Place, p: &Project, scene: &str) -> Vec<(String, String)> {
    let all = bytes(place);
    let part = format!("scenes/{scene}/");
    let main = format!("scenes/{scene}.toml");
    let files: Vec<&str> = all.keys().map(String::as_str).filter(|f| *f == main || f.starts_with(&part)).collect();
    let text = |file: &str| all.get(file).map(|b| String::from_utf8_lossy(b).into_owned());
    let read = read(&files, &text, &p.components).unwrap_or_else(|e| panic!("{e}"));
    let one = |o: skald_core::scene::object::Object| {
        let own = json!([o.pos.to_array(), o.rot, o.scale.to_array(), o.socket, o.ground, o.active, o.visible, o.tags]);
        let looks: Vec<(String, f64)> =
            o.looks.into_iter().map(|(k, v)| (k, v.value.as_f64().unwrap_or(-1.0))).collect();
        let looks: Vec<_> = looks.into_iter().filter(|l| l.1 != 0.0).collect();
        let full = |(word, stated): (&String, _)| json!([word, p.components.find(word).unwrap().full(stated)]);
        let inside: Vec<Value> = o.components.iter().map(full).collect();
        (o.path.text().to_string(), format!("{own} {looks:?} {}", json!(inside)))
    };
    read.into_iter().map(one).collect()
}
pub fn paths(p: &mut Project, args: Value) -> Vec<String> {
    let all = act(p, "object.list", args).more["objects"].clone();
    all.as_array().unwrap().iter().map(|o| o["path"].as_str().unwrap().to_string()).collect()
}
pub fn value(p: &mut Project, what: &str, key: &str) -> Value {
    act(p, "object.get", json!({"what": what, "key": key})).more["objects"][0]["value"].clone()
}
