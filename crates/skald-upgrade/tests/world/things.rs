use glam::{Quat, Vec3};
use serde_json::{Value, json};
use skald_scene::{EntityDesc, LightDesc, Scale, SceneDesc, object::Place};

const CLOSE: f64 = 1e-4;

pub struct Thing {
    pub name: String,
    pub at: Place,
    pub value: Value,
    pub shines: bool,
    pub more: bool,
}

pub fn hill(p: Vec3) -> f32 {
    3.0 + p.x * 0.11 - p.z * 0.07
}
pub fn thing(mut e: EntityDesc, name: String, at: Place) -> Thing {
    if let Some(l) = &mut e.light {
        l.dir = at.rot * l.dir;
    }
    let mut value = serde_json::to_value(&e).unwrap();
    let all = value.as_object_mut().unwrap();
    for key in ["name", "pos", "rot", "scale", "ground"] {
        all.remove(key);
    }
    let new = all.remove("components");
    let new =
        new.iter().filter_map(Value::as_object).flatten().filter(|c| !["camera", "wheel"].contains(&c.0.as_str()));
    let new = new.map(|(name, v)| (name.strip_prefix("part_").unwrap_or(name).to_string(), v.clone()));
    all["parts"].as_object_mut().unwrap().extend(new);
    let plain = serde_json::to_value(EntityDesc::default()).unwrap();
    let shines = e.light.is_some() && all.iter().all(|(k, v)| k == "light" || *v == plain[k]);
    Thing { name, at, value, shines, more: false }
}

pub fn old(s: &mut SceneDesc) -> Vec<Thing> {
    s.settle(|x, z| hill(Vec3::new(x, 0.0, z)));
    let rows = s.place.iter().flat_map(|p| p.rows.iter().map(|r| p.single(r)));
    let lamps = s.light.iter().map(|l| {
        let light = Some(LightDesc { pos: Vec3::ZERO, ..l.clone() });
        EntityDesc { light, pos: l.pos, ..Default::default() }
    });
    let one = |e: EntityDesc| {
        let up = if e.ground { hill(e.pos) } else { 0.0 };
        let at = Place { pos: e.pos + Vec3::Y * up, rot: e.quat(), scale: scale(e.scale) };
        let name = e.name.clone();
        thing(e, name, at)
    };
    s.entity.iter().cloned().chain(rows).chain(lamps).map(one).collect()
}
fn scale(s: Scale) -> Vec3 {
    s.vec()
}

pub fn compare(old: &[Thing], new: &[Thing]) -> Result<(), String> {
    let mut used = vec![false; new.len()];
    for o in old {
        let fits = |n: &Thing| named(&o.name, &n.name) && difference(o, n).is_none();
        match (0..new.len()).find(|i| !used[*i] && fits(&new[*i])) {
            Some(i) => used[i] = true,
            None => {
                let far = |n: &&Thing| (n.at.pos.distance(o.at.pos) * 1000.0) as i64;
                let free = || new.iter().zip(&used).filter(|(_, u)| !**u).map(|(n, _)| n);
                let same = free().find(|n| !o.name.is_empty() && named(&o.name, &n.name));
                let near = same.or_else(|| free().min_by_key(far));
                let why = near.map(|n| format!("'{}': {}", n.name, difference(o, n).unwrap_or_default()));
                let (name, pos) = (&o.name, o.at.pos);
                return Err(format!(
                    "'{name}' at {pos} is missing, the nearest is {}",
                    why.unwrap_or("nothing".into())
                ));
            }
        }
    }
    let left = new.iter().zip(used).find(|(n, used)| !used && !n.more);
    left.map_or(Ok(()), |(n, _)| Err(format!("'{}' at {} is new: {}", n.name, n.at.pos, n.value)))
}
fn named(old: &str, new: &str) -> bool {
    let mut rest = new.split('/');
    old.is_empty() || old.split('/').all(|part| rest.any(|r| r == part))
}
fn difference(o: &Thing, n: &Thing) -> Option<String> {
    let far = o.at.pos.distance(n.at.pos);
    if far as f64 > CLOSE {
        return Some(format!("{far} m away, at {} instead of {}", n.at.pos, o.at.pos));
    }
    let turned = |a: Quat, b: Quat| 1.0 - a.dot(b).abs();
    if !(o.shines && n.shines) {
        if turned(o.at.rot, n.at.rot) > 1e-5 {
            return Some(format!("turned {} instead of {}", n.at.rot, o.at.rot));
        }
        if o.at.scale.distance(n.at.scale) as f64 > CLOSE {
            return Some(format!("scale {} instead of {}", n.at.scale, o.at.scale));
        }
    }
    apart(&o.value, &n.value, "")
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
