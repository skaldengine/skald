use crate::Project;
use serde_json::{Map, Value, json};
use skald_core::{scene::object::Owner, script::declared};
use std::path::{Path, PathBuf};

const TREE: &str = "Hierarchy";
const FORM: &str = "Inspector";
const STREET: &str = "scenes/street.toml";
const CAR: &str = "prefabs/car.toml";
const BEFORE: &str = "\
[[object]]
model = \"crate\"
pos = [1, 0, 0]

[[object]]
model = \"crate\"
pos = [2, 0, 0]
";
const ALL: usize = 140;

fn example(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../skald-scene/tests/objects/game").join(file)
}

#[derive(Default)]
struct Hand(Vec<Value>);
impl Hand {
    fn key(&mut self, key: &str) {
        self.0.push(json!({ "key": key }));
        self.0.push(json!({ "wait": 2 }));
    }
    fn write(&mut self, text: &str) {
        self.0.push(json!({ "type": text }));
        self.key("Enter");
    }
    fn click(&mut self, name: &str, kind: &str, nth: Option<usize>) {
        self.0.push(json!({ "click": { "element": name, "kind": kind, "inside": FORM, "nth": nth } }));
    }
    fn row(&mut self, name: &str) {
        self.0.push(json!({ "click": { "element": name, "kind": "row", "inside": TREE } }));
        self.0.push(json!({ "check": { "element": name, "kind": "row", "inside": TREE, "on": true } }));
    }
    fn number(&mut self, name: &str, nth: usize, value: &str) {
        self.click(name, "number", Some(nth));
        self.write(value);
    }
    fn slider(&mut self, name: &str, value: &str) {
        self.click(name, "slider", None);
        self.write(value);
    }
    fn place(&mut self, at: [&str; 3]) {
        for (k, value) in at.iter().enumerate() {
            self.number("Pos", k + 1, value);
        }
    }
    fn name(&mut self, name: &str) {
        self.key("F2");
        self.key("Ctrl+A");
        self.write(name);
        self.0.push(json!({ "check": { "element": name, "kind": "row", "inside": TREE, "on": true } }));
    }
    fn component(&mut self, name: &str) {
        self.click("Add component", "button", None);
        self.write(name);
    }
    fn model(&mut self, name: &str) {
        self.component("model");
        self.click("Name", "choice", None);
        self.write(name);
    }
    fn file(&mut self, file: &str, text: &str, there: bool) {
        self.key("Ctrl+S");
        self.0.push(json!({ "file": { "path": file, (if there { "has" } else { "lacks" }): [text] } }));
    }
    fn done(&mut self, file: &str, text: &str) {
        self.file(file, text, true);
        self.key("Ctrl+Z");
        self.file(file, text, false);
        self.key("Ctrl+Y");
        self.file(file, text, true);
    }
    fn wheels(&mut self) {
        self.key("Alt+Shift+N");
        self.name("wheel_fl");
        self.done(STREET, "taxi/wheel_fl");
        self.row("wheel_fl");
        self.model("wheel");
        self.done(STREET, "model = \"wheel\"");
        self.place(["-0.8", "0.35", "-1.3"]);
        self.done(STREET, "pos = [-0.8, 0.35, -1.3]");
        self.component("wheel");
        self.click("Steer", "switch", None);
        self.done(STREET, "steer = true");
        self.key("Ctrl+D");
        self.name("wheel_fr");
        self.done(STREET, "taxi/wheel_fr");
        self.row("wheel_fr");
        self.number("Pos", 1, "0.8");
        self.number("Rot", 1, "180");
        self.done(STREET, "rot = [180, 0, 0]");
        self.row("wheel_fl");
        self.key("Ctrl+D");
        self.name("wheel_bl");
        self.number("Pos", 3, "1.3");
        self.done(STREET, "pos = [-0.8, 0.35, 1.3]");
        self.click("Reset Steer", "button", None);
        self.key("Ctrl+D");
        self.name("wheel_br");
        self.number("Rot", 1, "180");
        self.number("Pos", 1, "0.8");
        self.done(STREET, "pos = [0.8, 0.35, 1.3]");
        let of = |name: &str| json!({ "element": name, "kind": "row", "inside": TREE });
        let mut to = of("wheel_bl");
        to["by"] = json!([60, -9]);
        self.0.push(json!({ "drag": { "from": of("wheel_fr"), "to": to } }));
    }
    fn lamps(&mut self) {
        self.row("taxi");
        self.key("Alt+Shift+N");
        self.name("lamp_l");
        self.place(["-0.62", "0.66", "-2.05"]);
        self.component("light");
        self.done(STREET, "light");
        self.click("Kind", "choice", None);
        self.0.push(json!({ "click": { "element": "spot", "kind": "button" } }));
        self.done(STREET, "kind = \"spot\"");
        for (k, value) in ["0", "-0.075", "-1"].iter().enumerate() {
            self.number("Dir", k + 1, value);
        }
        self.click("Power", "button", None);
        self.slider("Power", "160");
        self.done(STREET, "power = 160");
        self.slider("Range", "70");
        self.done(STREET, "range = 70");
        self.key("Ctrl+D");
        self.name("lamp_r");
        self.number("Pos", 1, "0.62");
        self.done(STREET, "pos = [0.62, 0.66, -2.05]");
        self.row("taxi");
        self.key("Alt+Shift+N");
        self.name("driver_cam");
        self.place(["-0.36", "1.21", "0.3"]);
        self.component("camera");
        self.slider("Fov", "58");
        self.done(STREET, "fov = 58");
    }
    fn body(&mut self, power: &str) {
        self.row("taxi");
        self.component("body");
        self.number("Mass", 1, "1200");
        self.done(STREET, "1200");
        self.component("collider");
        self.done(STREET, "\"box\"");
        self.click("Size", "field", None);
        self.write("0.9, 0.6, 2.1");
        self.done(STREET, "size = [0.9, 0.6, 2.1]");
        self.number("Offset", 2, "0.7");
        self.done(STREET, "offset = [0, 0.7, 0]");
        self.component("vehicle");
        self.slider("Power", power);
        self.slider("Brake", "1500");
        self.done(STREET, "brake = 1500");
        self.component("driver");
        self.number("Speed", 1, "23");
        self.number("Speed", 1, "22");
        self.done(STREET, "speed = 22");
    }
    fn street(&mut self) {
        self.0.push(json!({ "run": "edit.prefab" }));
        self.write("car");
        self.done(STREET, "prefab = \"car\"");
        self.file(CAR, "[root]", true);
        self.row("lamp_l");
        self.slider("Power", "90");
        self.done(STREET, "90");
        self.row("taxi");
        self.key("Alt+Shift+N");
        self.name("flag");
        self.model("flag");
        self.number("Pos", 2, "1.4");
        self.done(STREET, "pos = [0, 1.4, 0]");
        self.0.push(json!({ "panel": "library" }));
        self.0.push(json!({ "click": { "element": "Prefabs", "kind": "row", "inside": "Library" } }));
        let tile = json!({ "element": "police", "kind": "tile", "inside": "Library" });
        self.0.push(json!({ "drag": { "from": tile, "to": { "view": [0.5, 0.6] } } }));
        self.name("patrol");
        self.done(STREET, "patrol");
        self.row("patrol");
        self.place(["0", "0", "5"]);
        self.number("Rot", 1, "90");
        self.done(STREET, "rot = [90, 0, 0]");
    }
}
fn meaning(game: &Path) -> [Vec<Value>; 2] {
    let script = "scripts/components/driver.luau";
    let text = std::fs::read_to_string(game.join(script)).unwrap();
    let mut p = skald_edit::Project::new(game);
    p.components.add(declared("driver", Owner::Game, script, &text).unwrap()).unwrap();
    p.open_scene("street").unwrap();
    [CAR, STREET].map(|file| {
        let all = p.objects(file).unwrap();
        let stated = |front: &str, values: &Map<String, Value>| -> Map<String, Value> {
            let usual = |key: &str| p.default_of(&format!("{front}{key}"));
            values.iter().filter(|(k, v)| usual(k).as_ref() != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        let one = |i: usize| {
            let values = p.object_values(&all, i);
            let parts: Map<String, Value> =
                values.components().iter().map(|(c, v)| (c.clone(), stated(&format!("{c}."), v).into())).collect();
            json!([all.path(i), all.prefab(i), stated("", values.own()), parts])
        };
        (0..all.len()).map(one).collect()
    })
}
fn sorted(mut all: Vec<Value>) -> Vec<Value> {
    all.sort_by_key(|one| one.to_string());
    all
}

#[test]
fn the_car_of_the_first_page_is_built_by_clicks_and_every_step_goes_back() {
    let game = Project::cellar("car");
    let top = game.0.parent().unwrap().to_path_buf();
    for name in ["car_body", "wheel", "flag", "crate"] {
        std::fs::copy(game.0.join("models/cube.skraw"), game.0.join(format!("models/{name}.skraw"))).unwrap();
    }
    std::fs::create_dir_all(game.0.join("scripts/components")).unwrap();
    for file in ["prefabs/police.toml", "scripts/components/driver.luau"] {
        std::fs::copy(example(file), game.0.join(file)).unwrap();
    }
    std::fs::write(game.0.join("scripts/street.luau"), "").unwrap();
    std::fs::write(game.0.join(STREET), BEFORE).unwrap();
    std::fs::write(top.join("before.toml"), BEFORE).unwrap();

    let [first, second] = meaning(&example(""));
    let power = first[0][3]["vehicle"]["power"].to_string();
    let mut hand = Hand::default();
    hand.0.push(json!({ "settle": 60 }));
    hand.0.push(json!({ "scene": "street" }));
    hand.key("Ctrl+Shift+N");
    hand.name("taxi");
    hand.model("car_body");
    hand.done(STREET, "car_body");
    hand.row("taxi");
    hand.place(["4", "0", "-12"]);
    hand.done(STREET, "pos = [4, 0, -12]");
    hand.wheels();
    hand.lamps();
    hand.body(&power);
    hand.street();
    hand.key("Ctrl+S");
    (0..ALL).for_each(|_| hand.0.push(json!({ "key": "Ctrl+Z" })));
    hand.key("Ctrl+S");
    hand.0.push(json!({ "file": { "path": STREET, "is": "before.toml" } }));
    hand.0.push(json!({ "file": { "path": CAR, "gone": true } }));
    (0..ALL).for_each(|_| hand.0.push(json!({ "key": "Ctrl+Y" })));
    hand.key("Ctrl+S");

    let steps = top.join("car.json");
    std::fs::write(&steps, serde_json::to_string_pretty(&hand.0).unwrap()).unwrap();
    game.run(steps.to_str().unwrap(), &["--size", "1920x2400"]);

    let [car, street] = meaning(&game.0);
    assert_eq!((car.len(), street.len()), (first.len(), second.len()));
    car.iter().zip(&first).for_each(|(now, then)| assert_eq!(now, then));
    sorted(street).iter().zip(&sorted(second)).for_each(|(now, then)| assert_eq!(now, then));
}
