use super::{Fault, Object, Values, sheet::BARE};
use crate::{EmitterDesc, EntityDesc};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

pub(super) const MOVES: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const SAME: [&str; 7] = ["sprite", "fire", "ladder", "rope", "boat", "plane", "collider"];
const KEPT: [&str; 2] = ["wheel", "camera"];
const ELSEWHERE: [&str; 2] = ["vehicle", "sound"];

pub(super) fn stated<'a>(o: &'a Object, name: &str) -> Option<&'a Values> {
    let is_on = |all: &&Values| all.get("active").is_none_or(|s| s.value != json!(false));
    o.components.get(name).filter(is_on)
}
fn whole(all: &Values) -> Map<String, Value> {
    all.iter().map(|(k, s)| (k.clone(), s.value.clone())).collect()
}
fn plain(all: &Values) -> Map<String, Value> {
    all.iter().filter(|(k, _)| *k != "active").map(|(k, s)| (k.clone(), s.value.clone())).collect()
}
pub(super) fn typed<T: DeserializeOwned>(o: &Object, name: &str, all: &Values) -> Result<T, Fault> {
    let at = all.values().next().map_or(&o.at, |s| &s.at);
    let wrong = |e: serde_json::Error| at.fault(format!("'{}', {name}: {e}", o.path));
    serde_json::from_value(Value::Object(plain(all))).map_err(wrong)
}

pub(super) fn describe(o: &Object) -> Result<EntityDesc, Fault> {
    let mut all = plain(&o.looks);
    all.insert("tags".into(), json!(o.tags));
    all.insert("visible".into(), json!(o.visible));
    all.insert("save".into(), json!(o.save));
    let (mut components, mut moves) = (Map::new(), Map::new());
    for (name, values) in &o.components {
        if stated(o, name).is_none() || KEPT.contains(&name.as_str()) {
            components.insert(name.clone(), Value::Object(whole(values)));
            continue;
        }
        if ELSEWHERE.contains(&name.as_str()) {
            continue;
        }
        let mut own = plain(values);
        let mut take = |key: &str| own.remove(key);
        match name.as_str() {
            "model" | "character" | "car" => drop(all.insert(name.clone(), take("name").unwrap_or_default())),
            "climb" | "breaks" => drop(all.insert(name.clone(), take("on").unwrap_or(json!(true)))),
            "falls" => drop(all.insert(name.clone(), take("mass").unwrap_or_default())),
            "body2d" => drop(all.insert("body".into(), Value::Object(own))),
            "body" => {
                all.insert("mass".into(), take("mass").unwrap_or(json!(1)));
                moves.extend(own.into_iter().filter(|m| MOVES.contains(&m.0.as_str())));
            }
            "light" => {
                own.entry("pos").or_insert(json!([0, 0, 0]));
                all.insert(name.clone(), Value::Object(own));
            }
            "effect" => {
                let short = own.len() == 1 && own.contains_key("name");
                let effect = if short { own.remove("name").unwrap_or_default() } else { Value::Object(own) };
                all.insert(name.clone(), effect);
            }
            same if SAME.contains(&same) => drop(all.insert(name.clone(), Value::Object(own))),
            _ => {
                let bare = if own.len() == 1 { own.remove(BARE) } else { None };
                components.insert(name.clone(), bare.unwrap_or_else(|| Value::Object(whole(values))));
            }
        }
    }
    if let Some(collider) = all.get_mut("collider").and_then(Value::as_object_mut) {
        collider.extend(moves);
    }
    all.insert("components".into(), Value::Object(components));
    let read = serde_json::from_value::<EntityDesc>(Value::Object(all));
    let mut e = read.map_err(|e| o.at.fault(format!("'{}': {e}", o.path)))?;
    e.sound = stated(o, "sound").map(|s| typed::<EmitterDesc>(o, "sound", s).map(Box::new)).transpose()?;
    Ok(e)
}
