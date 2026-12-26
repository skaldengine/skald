use crate::folder;
use serde_json::{Map, Value, json};
use skald_scene::{
    EntityDesc, SceneDesc,
    object::{Components, changed, written},
};

const ALL: &str = r#"
[[object]]
name = "crate"
model = "crate"
tint = [1, 0.5, 0.25, 0.5]
paint = { wood = "red" }
visible = false
tags = ["old"]
body = { mass = 12, gravity = 0.5, lock = ["turn"] }
collider = { shape = "box", size = [0.5, 0.5, 0.5], friction = 0.8 }
breaks = { on = false }
climb = { on = false }
[[object]]
name = "lamp"
glow = 2
light = { kind = "spot", power = 160, range = 70, dir = [0, -0.5, -1], color = [1, 0.8, 0.6] }
fire = { power = 3, tint = [0.2, 0.5, 1] }
sound = { sound = "hum", vol = 0.5 }
[[object]]
name = "guard"
character = "guard"
[[object]]
name = "sparks"
effect = "sparks"
climb = true
falls = 4
[[object]]
name = "smoke"
effect = { name = "smoke", scale = 2 }
light = true
ladder = { height = 5 }
rope = { length = 3, climb = false }
[[object]]
name = "ship"
boat = { speed = 9 }
plane = { speed = 90 }
sprite = { image = "sail", order = 2 }
body2d = { kind = "loose", bounce = 0.5 }
"#;

fn load(text: &str) -> Vec<EntityDesc> {
    SceneDesc::load(&folder(vec![("scenes/x.toml".into(), text.into())]), "x").unwrap().entity
}
fn plain(value: Value) -> Value {
    match value {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(all) => all.into_iter().map(plain).collect(),
        Value::Object(all) => all.into_iter().map(|(k, v)| (k, plain(v))).collect(),
        other => other,
    }
}

#[test]
fn an_object_says_what_its_file_said() {
    let file: toml::Table = ALL.parse().unwrap();
    let blocks = file["object"].as_array().unwrap();
    let made = load(ALL);
    assert_eq!(made.len(), blocks.len());
    for (e, block) in made.iter().zip(blocks) {
        let mut said: Map<String, Value> = serde_json::from_value(json!(block)).unwrap();
        let name = said.remove("name").unwrap();
        assert_eq!(plain(Value::Object(written(e, &Components::engine()))), plain(Value::Object(said)), "{name}");
    }
}
#[test]
fn what_is_as_usual_is_not_said() {
    let known = Components::engine();
    let all = load("[[object]]\nname = \"a\"\n[[object]]\nname = \"b\"\nlight = true\nbody = 1\ncollider = \"box\"\n");
    assert_eq!(Value::Object(written(&all[0], &known)), json!({}));
    assert_eq!(Value::Object(written(&all[1], &known)), json!({ "light": true, "body": true, "collider": "box" }));
}
#[test]
fn only_what_differs_is_a_change() {
    let known = Components::engine();
    let texts = [
        "model = \"crate\"\nglow = 2\nlight = { power = 160, range = 70 }\nclimb = true\n",
        "model = \"crate\"\nlight = { power = 90 }\ncollider = \"box\"\n",
    ];
    let [before, now] = texts.map(|text| load(&format!("[[object]]\nname = \"a\"\n{text}")).remove(0));
    let told = json!({ "glow": 0.0, "light.power": 90.0, "light.range": 18.0, "climb": false, "collider": "box" });
    assert_eq!(plain(Value::Object(changed(&now, &before, &known))), plain(told));
    assert_eq!(Value::Object(changed(&now, &now, &known)), json!({}));
}
