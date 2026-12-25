//! Welche Schlüssel es gibt und was gilt, wenn sie fehlen: genommen aus denselben Typen, mit denen die Engine liest.
use crate::{Kind, ThingKind};
use serde::Serialize;
use serde_json::{Value, json};
use skald_core::{
    phys::{BoatDesc, PlaneDesc},
    scene::{
        COLUMNS, CamDesc, ChainDesc, ClothDesc, DecalDesc, EffectAt, EntityDesc, FireDesc, IndoorDesc, JointDesc,
        KeyLightDesc, LightDesc, MistDesc, PhysicsDesc, ScatterDesc, TrafficDesc, VehicleDesc, VolumeDesc,
        object::{look, own},
    },
    traverse::{LadderDesc, RopeDesc},
    weather::{SkyDesc, WeatherDesc},
};
use std::sync::OnceLock;

/// Reihenfolge, in der ein neues Ding seine Schlüssel bekommt. Was fehlt, kommt danach.
const ORDER: [&str; 24] = [
    "name",
    "group",
    "prefab",
    "scene",
    "character",
    "model",
    "models",
    "count",
    "seed",
    "on",
    "pos",
    "center",
    "along",
    "path",
    "size",
    "radius",
    "rot",
    "scale",
    "ground",
    "columns",
    "color",
    "power",
    "tags",
    "collider",
];

pub(crate) fn order(key: &str) -> usize {
    match key {
        "rows" => usize::MAX,
        k => ORDER.iter().position(|o| *o == k).unwrap_or(ORDER.len()),
    }
}
fn plain<T: Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or_default()
}
/// Alle Schlüssel einer Art mit ihrer Vorgabe. `null`: Der Schlüssel darf fehlen und hat keine.
/// `key` ist der Name der Tabelle, für Arten ohne eigenen Typ kommt `null` zurück.
pub fn defaults(kind: Kind, key: &str) -> &'static Value {
    static ALL: OnceLock<Vec<(String, Value)>> = OnceLock::new();
    static NONE: Value = Value::Null;
    let all = ALL.get_or_init(|| {
        let mut v: Vec<(String, Value)> = ThingKind::ALL.iter().map(|k| (k.key().into(), thing(*k))).collect();
        v.push(("env".into(), plain(&skald_render::Env::default())));
        v.push(("camera".into(), plain(&CamDesc::default())));
        v.push(("fire".into(), plain(&FireDesc::default())));
        v.push(("key_light".into(), plain(&KeyLightDesc::default())));
        v.push(("compute".into(), plain(&skald_render::ComputeDesc::default())));
        v.push(("screen".into(), plain(&skald_render::ScreenDesc::default())));
        v.push(("physics".into(), plain(&PhysicsDesc::default())));
        v.push(("traffic".into(), plain(&TrafficDesc::default())));
        v.push(("sky".into(), plain(&SkyDesc::default())));
        v.push(("weather".into(), plain(&WeatherDesc::default())));
        v
    });
    let name = match kind {
        Kind::Thing(k) => k.key(),
        Kind::Table => key,
        Kind::Root => return &NONE,
    };
    all.iter().find(|a| a.0 == name).map_or(&NONE, |a| &a.1)
}
fn object() -> Value {
    let fields = own().fields.iter().chain(&look().fields);
    let all = fields.map(|f| (f.name.clone(), f.default.clone().unwrap_or_default()));
    let more = json!({ "name": "", "prefab": "", "set": null, "without": [] });
    all.chain(more.as_object().cloned().unwrap_or_default()).collect()
}
fn thing(k: ThingKind) -> Value {
    let mut v = match k {
        ThingKind::Object => return object(),
        ThingKind::Entity => plain(&EntityDesc::default()),
        ThingKind::Place => {
            let mut v = plain(&EntityDesc::default());
            let o = v.as_object_mut().unwrap();
            ["character", "pos"].iter().for_each(|k| drop(o.remove(*k)));
            o.insert("columns".into(), json!(COLUMNS));
            v
        }
        ThingKind::Prefab => json!({
            "prefab": "", "pos": [0.0, 0.0, 0.0], "rot": [0.0, 0.0, 0.0], "scale": 1.0, "ground": false,
            "set": null, "without": [], "columns": null,
        }),
        ThingKind::Scatter => plain(&ScatterDesc::default()),
        ThingKind::Light => plain(&LightDesc::default()),
        ThingKind::Decal => plain(&DecalDesc::default()),
        ThingKind::Water => plain(&skald_render::WaterDesc::default()),
        ThingKind::Mist => plain(&MistDesc::default()),
        ThingKind::Indoor => plain(&IndoorDesc::default()),
        ThingKind::Joint => plain(&JointDesc::default()),
        ThingKind::Rope => plain(&ChainDesc::default()),
        ThingKind::Cloth => plain(&ClothDesc::default()),
        ThingKind::Volume => plain(&VolumeDesc::default()),
        ThingKind::Vehicle => plain(&VehicleDesc::default()),
        ThingKind::Zone => json!({
            "scene": "", "pos": [0.0, 0.0, 0.0], "size": null, "near": 150.0, "stand_in": "",
        }),
    };
    let o = v.as_object_mut().unwrap();
    o.insert("name".into(), json!(""));
    o.insert("group".into(), json!(""));
    v
}
/// Vorgabe unter einem Weg wie `light.power`, auch in Tabellen, die selbst fehlen dürfen
pub fn default(kind: Kind, key: &str, path: &str) -> Option<Value> {
    let path = crate::text::Path::parse(path).ok()?;
    let mut at = defaults(kind, key).clone();
    for p in path.parts() {
        at = match (at.get(p), p.as_str(), at.is_object()) {
            (Some(Value::Null), "light", _) => plain(&LightDesc::default()),
            (Some(Value::Null), "fire", _) => plain(&FireDesc::default()),
            (Some(Value::Null), "effect", _) => plain(&EffectAt::default()),
            (Some(Value::Null), "collider", _) => json!({"shape": null, "size": [], "offset": [0.0, 0.0, 0.0]}),
            (Some(Value::Null), "boat", _) => plain(&BoatDesc::default()),
            (Some(Value::Null), "plane", _) => plain(&PlaneDesc::default()),
            (Some(Value::Null), "ladder", _) => plain(&LadderDesc::default()),
            (Some(Value::Null), "rope", _) => plain(&RopeDesc::default()),
            (Some(Value::Null), "contact", _) => plain(&skald_render::ContactDesc::default()),
            (Some(Value::Null), "sim", _) => plain(&skald_render::SimDesc::default()),
            (Some(Value::Null), "swell", _) => plain(&skald_render::SwellDesc::default()),
            (Some(Value::Null), "sea", _) => plain(&skald_render::SeaDesc::default()),
            (Some(Value::Null), "picture", _) if key == "screen" => plain(&skald_render::PictureDesc::default()),
            (Some(v), _, _) => v.clone(),
            (None, _, false) => at.get(p.parse::<usize>().ok()?)?.clone(),
            _ => return None,
        };
    }
    Some(at)
}
/// Derselbe Wert für die Engine? Sie rechnet mit `f32`, und `1` ist dasselbe wie `1.0`.
pub fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64().map(|x| x as f32) == b.as_f64().map(|x| x as f32),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| equal(v, w)))
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_reach_into_optional_tables() {
        let e = Kind::Thing(ThingKind::Entity);
        let is = |p: &str, v: Value| assert!(equal(&default(e, "entity", p).unwrap(), &v), "{p}");
        is("light.dir", json!([0, -1, 0]));
        is("light.dir.1", json!(-1));
        is("scale", json!(1));
        is("boat.bow", json!(2.2));
        is("plane.stall", json!(22));
        is("ladder.height", json!(3));
        assert!(equal(&default(Kind::Table, "env", "contact.dirt").unwrap(), &json!(0.6)));
        is("group", json!(""));
        assert!(default(e, "entity", "nosuch").is_none());
        assert_eq!(default(Kind::Table, "gold", "blend"), None);
        assert!(equal(&default(Kind::Table, "env", "wind").unwrap(), &json!(1)));
        assert!(equal(&default(Kind::Table, "sky", "latitude").unwrap(), &json!(47)));
        assert!(equal(&default(Kind::Table, "weather", "sounds.rain").unwrap(), &json!("")));
        assert!(equal(&default(Kind::Table, "compute", "size.1").unwrap(), &json!(256)));
        assert!(equal(&default(Kind::Table, "screen", "at").unwrap(), &json!("after")));
        let object = |p: &str| default(Kind::Thing(ThingKind::Object), "object", p);
        assert_eq!((object("active"), object("snow")), (Some(json!(true)), Some(json!(-1.0))));
        assert_eq!((object("at"), object("group")), (Some(Value::Null), None));
        assert_eq!(default(Kind::Root, "", "remember"), None);
    }
}
