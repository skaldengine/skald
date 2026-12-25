//! `anims/<name>.toml`: jede Tabelle ist eine Animation aus Haltungen oder ein Stück einer Aufnahme.
use serde_json::{Value, json};
use skald_edit::{Info, Project, ThingId};

#[derive(Clone, Debug)]
pub struct Clip {
    /// Tiere haben andere Schlüssel
    pub beast: bool,
    pub name: String,
    pub thing: ThingId,
    pub v: Value,
    /// Haltung, bevor die erste eigene gilt: aus `base`, was von der stehenden abweicht
    pub start: Value,
}
/// Körperteile auf der Zeitachse und die Schlüssel, die zu ihnen gehören
const PARTS: &[(&str, &[&str])] = &[
    ("Hips", &["hips", "hips_rot"]),
    ("Back and head", &["spine", "chest", "head"]),
    ("Right hand", &["hand_r", "elbow_r", "blade", "roll"]),
    ("Left hand", &["hand_l", "elbow_l", "blade_l"]),
    ("Fists", &["grip", "two"]),
    ("Legs", &["foot_l", "foot_r", "knees", "exact"]),
    ("Way", &["move"]),
];

pub fn read(p: &Project, file: &str, beast: bool) -> Vec<Clip> {
    let own = p.list(file).into_iter().filter(|i| !i.key.is_empty());
    let clip = |i: Info| Clip {
        beast,
        v: p.values(i.id).cloned().unwrap_or_default(),
        name: i.key,
        thing: i.id,
        start: Value::Null,
    };
    let mut all: Vec<_> = own.map(clip).collect();
    for i in 0..all.len() {
        all[i].start = start(&all, all[i].v["base"].as_str(), 0);
    }
    all
}
/// Erste Haltung von `name`, mit der Haltung, auf der sie selbst beruht
fn start(all: &[Clip], name: Option<&str>, deep: usize) -> Value {
    let Some(c) = name.and_then(|n| all.iter().find(|c| c.name == n)).filter(|_| deep < 8) else { return json!({}) };
    let mut out = start(all, c.v["base"].as_str(), deep + 1);
    for (k, v) in c.keys().first().and_then(|k| k.as_object()).into_iter().flatten() {
        out[k] = v.clone();
    }
    out
}
pub fn time(v: &Value) -> f32 {
    v["t"].as_f64().unwrap_or(0.0) as f32
}
impl Clip {
    pub fn parts(&self) -> &'static [(&'static str, &'static [&'static str])] {
        if self.beast { super::beast::PARTS } else { PARTS }
    }
    fn neutral(&self, key: &str) -> Value {
        if self.beast { super::beast::neutral(key) } else { neutral(key) }
    }
    pub fn keys(&self) -> &[Value] {
        self.v["key"].as_array().map_or(&[], |a| a)
    }
    pub fn events(&self) -> &[Value] {
        self.v["event"].as_array().map_or(&[], |a| a)
    }
    pub fn motion(&self) -> Option<&str> {
        self.v["motion"].as_str()
    }
    /// Dauer. `whole` ist die der ganzen Aufnahme
    pub fn secs(&self, whole: Option<f32>) -> f32 {
        let n = |k: &str| self.v[k].as_f64().map(|x| x as f32);
        match self.motion() {
            Some(_) => {
                let whole = whole.unwrap_or(1.0);
                (n("to").unwrap_or(whole).min(whole) - n("from").unwrap_or(0.0)).max(0.0)
            }
            None => self.keys().last().map_or(0.0, time),
        }
    }
    /// Was vor dem Schlüssel `nr` zuletzt für `key` galt. Jede Haltung nennt nur, was sich ändert
    pub fn before(&self, nr: usize, key: &str) -> Value {
        let own = self.keys().iter().take(nr).rev().map(|k| &k[key]).find(|v| !v.is_null());
        own.or(self.start.get(key)).cloned().unwrap_or_else(|| self.neutral(key))
    }
    /// Haltung, die genau hier steht
    pub fn at(&self, t: f32) -> Option<usize> {
        self.keys().iter().position(|k| (time(k) - t).abs() < 0.004)
    }
    /// Was zur Zeit `t` für `key` gilt
    pub fn value(&self, t: f32, key: &str) -> Value {
        let (nr, v) = match self.at(t) {
            Some(nr) => (nr, self.keys()[nr].clone()),
            None => self.between(t),
        };
        v.get(key).cloned().unwrap_or_else(|| self.before(nr, key))
    }
    /// Neuer Schlüssel bei `t`, der die Bewegung lässt, wie sie ist. Rückgabe: Nummer und Werte
    pub fn between(&self, t: f32) -> (usize, Value) {
        let keys = self.keys();
        let nr = keys.iter().take_while(|k| time(k) <= t).count();
        let mut out = json!({ "t": super::round(t) });
        let (Some(a), Some(b)) = (nr.checked_sub(1).and_then(|i| keys.get(i)), keys.get(nr)) else { return (nr, out) };
        let u = ((t - time(a)) / (time(b) - time(a)).max(1e-4)).clamp(0.0, 1.0);
        let u = ease(b["ease"].as_str().unwrap_or("weich"), u);
        for (k, to) in b.as_object().into_iter().flatten().filter(|k| k.0 != "t" && k.0 != "ease") {
            out[k] = mix(&self.before(nr, k), to, u);
        }
        (nr, out)
    }
}
fn mix(a: &Value, b: &Value, u: f32) -> Value {
    let one = |a: &Value, b: &Value| {
        let (a, b) = (a.as_f64().unwrap_or(0.0), b.as_f64().unwrap_or(0.0));
        super::round((a + (b - a) * u as f64) as f32)
    };
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.iter().zip(y).map(|(a, b)| one(a, b)).collect(),
        _ => one(a, b),
    }
}
/// Dieselben Kurven wie in der Engine
fn ease(name: &str, u: f32) -> f32 {
    match name {
        "rein" => u.powf(2.5),
        "raus" => 1.0 - (1.0 - u).powf(2.5),
        "linear" => u,
        "halt" => 0.0,
        _ => u * u * (3.0 - 2.0 * u),
    }
}
/// Stehende Haltung der Engine, siehe Anleitung „Pose keys“
fn neutral(key: &str) -> Value {
    match key {
        "hand_l" => json!([-0.26, -0.56, -0.04]),
        "hand_r" => json!([0.26, -0.56, -0.04]),
        "blade" | "blade_l" => json!([0, 0, -1]),
        "grip" => json!([0.35, 0.35]),
        "foot_l" => json!([-0.11, 0, 0, 8]),
        "foot_r" => json!([0.11, 0, 0, -8]),
        "knees" | "move" => json!([0, 0]),
        "elbow_l" | "elbow_r" | "roll" | "two" | "exact" => json!(0),
        "ease" => json!("weich"),
        _ => json!([0, 0, 0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip() -> Clip {
        let v = json!({ "key": [
            { "t": 0, "hand_r": [0, 0, 0] },
            { "t": 1, "hand_r": [1, 0, 0], "ease": "linear", "elbow_r": 40 },
            { "t": 2, "hips": [0, -1, 0] },
        ] });
        Clip { beast: false, name: "x".into(), thing: ThingId(1), v, start: json!({}) }
    }
    #[test]
    fn a_key_in_between_changes_nothing() {
        let c = clip();
        let (nr, v) = c.between(0.25);
        assert_eq!((nr, &v), (1, &json!({ "t": 0.25, "hand_r": [0.25, 0, 0], "elbow_r": 10 })));
        assert_eq!(c.between(3.0), (3, json!({ "t": 3 })));
        assert_eq!((c.before(2, "hand_r"), c.secs(None)), (json!([1, 0, 0]), 2.0));
        assert_eq!((c.at(1.001), c.at(0.5)), (Some(1), None));
        assert_eq!((c.value(1.0, "elbow_r"), c.value(0.5, "hand_r")), (json!(40), json!([0.5, 0, 0])));
        assert_eq!((c.value(2.0, "hand_r"), c.value(0.0, "two")), (json!([1, 0, 0]), json!(0)));
    }
    #[test]
    fn a_recording_that_begins_behind_its_end_lasts_no_time() {
        let of = |v: Value| Clip { v, ..clip() };
        assert_eq!(of(json!({ "motion": "run", "from": 0.5 })).secs(Some(2.0)), 1.5);
        assert_eq!(of(json!({ "motion": "run", "from": 3.0 })).secs(Some(2.0)), 0.0);
        assert_eq!(of(json!({ "motion": "run", "from": 1.5, "to": 1.0 })).secs(Some(2.0)), 0.0);
    }
    #[test]
    fn every_pose_key_belongs_to_a_part() {
        for beast in [false, true] {
            let c = Clip { beast, ..clip() };
            let all: Vec<_> = c.parts().iter().flat_map(|p| p.1).collect();
            let fields = super::super::fields::pose(&c, 0);
            for f in &fields {
                let k = f.path.rsplit('.').next().unwrap();
                assert!(["t", "ease"].contains(&k) || all.contains(&&k), "{k}");
            }
            assert_eq!(fields.len(), all.len() + 2);
        }
    }
    #[test]
    fn the_lab_has_poses_and_recordings() {
        let mut p = Project::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/lab"));
        p.open("anims/animation_held.toml").unwrap();
        let all = read(&p, "anims/animation_held.toml", false);
        let of = |n: &str| all.iter().find(|c| c.name == n).unwrap();
        let c = Clip { start: start(&all, Some("guard"), 0), ..clip() };
        assert_eq!(c.before(0, "hand_l"), of("guard").keys()[0]["hand_l"]);
        assert!(of("guard").keys().len() == 1 && of("strike1").motion() == Some("held/strike1"));
    }
}
