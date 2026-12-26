mod components;
mod loading;
mod merge;
mod reading;
mod same;
mod short;
mod written;

use serde_json::json;
use skald_files::Workspace;
use skald_scene::object::{Component, Components, Fault, Field, Object, Owner, Want, read};
use skald_ui::Folder;
use std::path::PathBuf;

pub fn file(name: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/objects").join(name);
    std::fs::read_to_string(path).ok().map(|text| text.replace("\r\n", "\n"))
}
pub fn table(name: &str) -> toml::Table {
    file(name).unwrap().parse().unwrap()
}
pub fn driver() -> Component {
    let speed = Field { name: "speed".into(), want: Want::Number, default: Some(json!(22)), ..Default::default() };
    let lamps = json!(["lamp_l", "lamp_r"]);
    let lamps = Field { name: "lamps".into(), want: Want::Objects, default: Some(lamps), ..Default::default() };
    Component {
        name: "driver".into(),
        from: Owner::Game,
        file: "scripts/components/driver.luau".into(),
        fields: vec![speed, lamps],
        ..Default::default()
    }
}
pub fn known() -> Components {
    let mut all = Components::engine();
    all.add(driver()).unwrap();
    all
}
pub fn scene(name: &str) -> Vec<Object> {
    let text = |name: &str| file(&format!("game/{name}"));
    read(&[&format!("scenes/{name}.toml")], &text, &known()).unwrap_or_else(|e| panic!("{e}"))
}
pub fn text_as_scene(scene: &str, prefabs: Option<&toml::Table>) -> Result<Vec<Object>, Fault> {
    let text = |name: &str| {
        let own = || prefabs?.get(name.strip_prefix("prefabs/")?.strip_suffix(".toml")?)?.as_str().map(String::from);
        if name == "scenes/x.toml" { Some(scene.to_string()) } else { own().or_else(|| file(&format!("game/{name}"))) }
    };
    read(&["scenes/x.toml"], &text, &known())
}
pub fn one<'a>(all: &'a [Object], path: &str) -> &'a Object {
    all.iter().find(|o| o.path.text() == path).unwrap_or_else(|| panic!("there is no '{path}'"))
}
pub fn folder(files: Vec<(String, String)>) -> Folder {
    let root = Workspace::flat(std::env::temp_dir().join("skald_scene_without_files"));
    let info = toml::from_str("title = \"x\"\nstart = \"x\"\n").unwrap();
    let folder = Folder::with(&root, &root.game("x"), info);
    folder.unsaved.replace(files.into_iter().map(|(name, text)| (name, text.into())).collect());
    folder
}
