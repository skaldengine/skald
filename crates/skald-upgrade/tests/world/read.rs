use crate::{
    shim::{self, VALUE},
    things::{Thing, hill, thing},
};
use glam::Vec3;
use serde_json::{Map, Value, json};
use skald_scene::{
    EntityDesc,
    object::{Object, Values, read},
};
use skald_upgrade::Files;
use std::collections::BTreeMap;

const MOVES: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const PLAIN: [&str; 14] = [
    "character",
    "car",
    "sprite",
    "fire",
    "effect",
    "climb",
    "ladder",
    "rope",
    "boat",
    "plane",
    "breaks",
    "falls",
    "collider",
    "light",
];
const NEW: [&str; 3] = ["vehicle", "wheel", "sound"];

pub fn new(files: &Files, scene: &[String]) -> Result<Vec<Thing>, String> {
    let mut texts = BTreeMap::new();
    for (file, bytes) in files {
        if scene.contains(file) || (file.starts_with("prefabs/") && file.ends_with(".toml")) {
            let text = String::from_utf8_lossy(bytes);
            texts.insert(file.clone(), shim::objects(&text).map_err(|e| format!("{file}: {e}"))?);
        }
    }
    let known = shim::components(texts.values())?;
    let text = |file: &str| texts.get(file).and_then(|t| toml::to_string(t).ok());
    let list: Vec<&str> = scene.iter().map(String::as_str).collect();
    let all = read(&list, &text, &known).map_err(|e| e.to_string())?;
    let flat = Object::places(&all);
    let ground = |mut i: usize| loop {
        if all[i].ground {
            return hill(flat[i].pos);
        }
        match all[i].parent {
            Some(p) => i = p,
            None => return 0.0,
        }
    };
    let one = |(i, o): (usize, &Object)| -> Result<Thing, String> {
        let mut at = flat[i];
        at.pos.y += ground(i);
        let mut e = entity(o).map_err(|e| format!("'{}': {e}", o.path))?;
        let up = |p: Vec3| match o.parent {
            Some(k) => flat[k].pos + flat[k].rot * (flat[k].scale * p) + Vec3::Y * ground(k),
            None => p,
        };
        let light = e.light.iter_mut().filter_map(|l| l.target.as_mut());
        light.chain(e.rope.iter_mut().filter_map(|r| r.end.as_mut())).for_each(|p| *p = up(*p));
        let empty = o.components.is_empty() && o.looks.is_empty() && o.tags.is_empty();
        let more = empty || o.components.contains_key("wheel");
        Ok(Thing { more, ..thing(e, o.path.text().into(), at) })
    };
    all.iter().enumerate().map(one).collect()
}

fn value(all: &Values) -> Value {
    match all.get(VALUE) {
        Some(one) if all.len() == 1 => one.value.clone(),
        _ => Value::Object(all.iter().map(|(k, s)| (k.clone(), s.value.clone())).collect()),
    }
}
fn entity(o: &Object) -> Result<EntityDesc, String> {
    let mut all: Map<String, Value> = o.looks.iter().map(|(k, s)| (k.clone(), s.value.clone())).collect();
    all.insert("tags".into(), json!(o.tags));
    all.insert("visible".into(), json!(o.visible));
    all.insert("save".into(), json!(o.save));
    let (mut parts, mut moves) = (Map::new(), Map::new());
    for (name, values) in o.components.iter().filter(|c| !NEW.contains(&c.0.as_str())) {
        let mut value = value(values);
        match name.as_str() {
            "model" => drop(all.insert("model".into(), value["name"].take())),
            "body2d" => drop(all.insert("body".into(), value)),
            "body" => {
                let mass = value.get("mass").cloned().unwrap_or(json!(1));
                all.insert("mass".into(), mass);
                let own = value.as_object().into_iter().flatten();
                moves.extend(own.filter(|m| MOVES.contains(&m.0.as_str())).map(|(k, v)| (k.clone(), v.clone())));
            }
            plain if PLAIN.contains(&plain) => {
                if let Some(light) = value.as_object_mut().filter(|_| plain == "light") {
                    light.entry("pos").or_insert(json!([0, 0, 0]));
                }
                all.insert(plain.into(), value);
            }
            part => drop(parts.insert(part.strip_prefix("part_").unwrap_or(part).into(), value)),
        }
    }
    if let Some(collider) = all.get_mut("collider").and_then(Value::as_object_mut) {
        collider.extend(moves);
    }
    all.insert("parts".into(), Value::Object(parts));
    serde_json::from_value(Value::Object(all)).map_err(|e| e.to_string())
}
