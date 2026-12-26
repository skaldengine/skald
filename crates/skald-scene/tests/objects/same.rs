use crate::{folder, table};
use glam::{Quat, Vec3};
use serde_json::{Value, json};
use skald_scene::{EntityDesc, LightDesc, SceneDesc, VehicleDesc, object::Place};

const CLOSE: f64 = 1e-4;

struct Thing {
    name: String,
    at: Place,
    value: Value,
}
fn hill(x: f32, z: f32) -> f32 {
    3.0 + x * 0.11 - z * 0.07
}
fn bare(e: &EntityDesc) -> Value {
    let mut value = serde_json::to_value(e).unwrap();
    let all = value.as_object_mut().unwrap();
    ["name", "pos", "rot", "scale", "ground"].iter().for_each(|key| drop(all.remove(*key)));
    let new = all.remove("components");
    let new =
        new.iter().filter_map(Value::as_object).flatten().filter(|c| !["camera", "wheel"].contains(&c.0.as_str()));
    let new = new.map(|(name, v)| (name.strip_prefix("part_").unwrap_or(name).to_string(), v.clone()));
    all["parts"].as_object_mut().unwrap().extend(new);
    value
}
fn thing(mut e: EntityDesc) -> Option<Thing> {
    let up = if e.ground { hill(e.pos.x, e.pos.z) } else { 0.0 };
    let mut at = Place { pos: e.pos + Vec3::Y * up, rot: e.quat(), scale: e.scale.vec() };
    if let Some(light) = &mut e.light {
        light.dir = at.rot * light.dir;
    }
    let (value, plain) = (bare(&e), bare(&EntityDesc::default()));
    if value == plain {
        return None;
    }
    let shines = e.light.is_some() && value.as_object().unwrap().iter().all(|(k, v)| k == "light" || *v == plain[k]);
    if shines {
        (at.rot, at.scale) = (Quat::IDENTITY, Vec3::ONE);
    }
    Some(Thing { name: e.name, at, value })
}
fn wheels(s: &SceneDesc) -> Vec<Thing> {
    let mut all = vec![];
    for v in &s.vehicle {
        let car = s.entity.iter().find(|e| e.name == v.body).unwrap();
        let car = Place { pos: car.pos, rot: car.quat(), scale: car.scale.vec() };
        for w in v.wheel.iter().filter(|w| !w.model.is_empty()) {
            let rot = Quat::from_rotation_y(w.turn.to_radians());
            let e = EntityDesc { model: w.model.clone(), ..Default::default() };
            let at = car.below(Place { pos: w.at, rot, scale: Vec3::ONE });
            all.push(Thing { at, ..thing(e).unwrap() });
        }
    }
    all
}
fn things(s: &mut SceneDesc) -> Vec<Thing> {
    s.settle(hill);
    let rows = s.place.iter().flat_map(|p| p.rows.iter().map(|r| p.single(r)));
    let lamps = s.light.iter().map(|l| {
        let light = Some(LightDesc { pos: Vec3::ZERO, ..l.clone() });
        EntityDesc { light, pos: l.pos, ..Default::default() }
    });
    let all = s.entity.iter().cloned().chain(rows).chain(lamps).filter_map(thing);
    let mut all: Vec<Thing> = all.chain(wheels(s)).collect();
    all.sort_by_cached_key(|t| {
        let pos = t.at.pos.to_array().map(|x| (x * 100.0).round() as i32);
        (pos, t.value.to_string())
    });
    all
}
fn vehicles(s: &SceneDesc) -> Value {
    let one = |v: &VehicleDesc| {
        let mut v = v.clone();
        v.wheel.iter_mut().for_each(|w| w.model.clear());
        serde_json::to_value(v).unwrap()
    };
    Value::Array(s.vehicle.iter().map(one).collect())
}
fn apart(o: &Value, n: &Value, at: &str) -> Option<String> {
    match (o, n) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            ((a - b).abs() > CLOSE * a.abs().max(1.0)).then(|| format!("{at} is {b} instead of {a}"))
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            a.iter().zip(b).enumerate().find_map(|(i, (a, b))| apart(a, b, &format!("{at}[{i}]")))
        }
        (Value::Object(a), Value::Object(b)) => {
            let (none, mut keys) = (json!(null), a.keys().chain(b.keys()));
            keys.find_map(|k| apart(a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none), &format!("{at}.{k}")))
        }
        _ => (o != n).then(|| format!("{at} is {n} instead of {o}")),
    }
}
fn difference(o: &Thing, n: &Thing) -> Option<String> {
    if !o.name.is_empty() && !n.name.is_empty() && o.name != n.name {
        return Some(format!("it is called '{}' instead of '{}'", n.name, o.name));
    }
    if !o.at.is_near(n.at, CLOSE as f32) {
        return Some(format!("it stands at {:?} instead of {:?}", n.at, o.at));
    }
    apart(&o.value, &n.value, "")
}

#[test]
fn both_forms_give_the_same_world() {
    let all = table("same.toml");
    let text = |v: &toml::Value| v.as_str().unwrap().to_string();
    let prefabs = all["prefabs"].as_table().unwrap().iter();
    let prefabs: Vec<_> = prefabs.map(|(name, t)| (format!("prefabs/{name}.toml"), text(t))).collect();
    let mut wrong = vec![];
    for case in all["case"].as_array().unwrap() {
        let name = text(&case["name"]);
        let load = |form: &str| {
            let mut files = prefabs.clone();
            files.push(("scenes/x.toml".to_string(), text(&case[form])));
            SceneDesc::load(&folder(files), "x").map_err(|e| format!("{name}, {form}: {e:#}"))
        };
        let (mut old, mut new) = match (load("old"), load("new")) {
            (Ok(old), Ok(new)) => (old, new),
            (old, new) => {
                wrong.extend([old.err(), new.err()].into_iter().flatten());
                continue;
            }
        };
        wrong.extend(apart(&vehicles(&old), &vehicles(&new), "vehicle").map(|why| format!("{name}: {why}")));
        let (old, new) = (things(&mut old), things(&mut new));
        assert!(!old.is_empty(), "{name}: there is nothing to compare");
        if old.len() != new.len() {
            wrong.push(format!("{name}: {} things instead of {}", new.len(), old.len()));
        }
        for (o, n) in old.iter().zip(&new) {
            wrong.extend(difference(o, n).map(|why| format!("{name}, '{}': {why}", o.name)));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
