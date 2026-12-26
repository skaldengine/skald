use super::Play;
use serde_json::{Value, json};
use skald_core::script::Told;

const GATE: &str = "local Gate = component({ speed = 1, move = v3(0, 2, 0), needs = object(), lamps = objects(), when = function() end })\n\
function Gate:start() self.speed, self.time, self.car = 3, 1.5, self.object end\nreturn Gate\n";
const SCENE: &str = "[[object]]\nname = \"post\"\n[[object]]\nname = \"post/lever\"\n\
[[object]]\nname = \"gate\"\ngate = { move = [0, 2], needs = \"lever\", lamps = [\"post\"] }\n";

fn told(p: &Play, id: u32) -> Told {
    let names: Vec<(u32, String)> =
        p.g.world.borrow().entities.iter().map(|e| (e.id, e.name.clone())).filter(|e| !e.1.is_empty()).collect();
    let named = |id: u32| names.iter().find(|e| e.0 == id).map(|e| e.1.clone());
    p.g.script.told(&[id], &named).unwrap().remove(&id).unwrap()
}
fn plain(told: &Told) -> Value {
    let one = |v: &Value| v.as_f64().map_or_else(|| v.clone(), |v| json!(v));
    let gate = told.components["gate"].as_object().unwrap();
    gate.iter().map(|(k, v)| (k.clone(), one(v))).collect()
}
#[test]
fn a_component_tells_its_values_as_a_file_writes_them() {
    let files = [("scenes/s.toml", SCENE), ("scripts/components/gate.luau", GATE)];
    let mut p = Play::new("told", &files);
    let gate = p.g.world.borrow().find("gate").unwrap();
    let first = told(&p, gate);
    let file = json!({ "speed": 3.0, "move": [0, 2], "needs": "lever", "lamps": ["post"] });
    assert_eq!(plain(&first), file);
    assert_eq!(first.variables.iter().collect::<Vec<_>>(), ["gate.time"]);
    assert!(first.lost.is_empty());
    p.eval(
        "local g = world:find('gate'):get('gate') g.move = v3(1, 0, 0) g.needs = world:find('post')\n\
         g.lamps = { world:spawn({ pos = v3() }) } g.active = false",
    );
    let then = told(&p, gate);
    let now = json!({ "speed": 3.0, "move": [1.0, 0.0, 0.0], "needs": "/post", "lamps": ["post"], "active": false });
    assert_eq!(plain(&then), now);
    assert_eq!(then.lost.iter().collect::<Vec<_>>(), ["gate.lamps"]);
    p.fine();
}
