//! Dinge in ein anderes Koordinatensystem bringen, so wie die Engine es mit denen eines Prefabs tut: hinein, heraus und
//! von einem ins andere.
mod water;

use super::Project;
use crate::{Item, ThingId, Value, json};
use anyhow::Result;
use glam::{DQuat, DVec3, EulerRot, Vec3};
use skald_core::scene::{DecalDesc, PinDesc, WheelDesc};

/// Lage, in der ein Prefab steht: Was darin bei `p` liegt, liegt in der Welt bei `pos + rot * p * scale`
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub pos: DVec3,
    pub rot: DQuat,
    /// Dieselbe Drehung in Grad, um y, x und z. Nur um y gedreht bleibt jede Zahl genau, wie sie im Text steht
    deg: [f64; 3],
    pub scale: f64,
}
impl Default for Spot {
    fn default() -> Self {
        Self::new(DVec3::ZERO, [0.0; 3], 1.0)
    }
}
impl Spot {
    pub fn new(pos: DVec3, deg: [f64; 3], scale: f64) -> Self {
        Self { pos, rot: turn(deg), deg, scale }
    }
    /// Aus den Werten eines `[[prefab]]`. `get` liest einen Schlüssel
    pub fn of(get: impl Fn(&str) -> Option<Value>) -> Self {
        let pos = get("pos").as_ref().and_then(vec3).unwrap_or_default();
        let deg = get("rot").as_ref().and_then(angles).unwrap_or_default().to_array();
        let scale = get("scale").and_then(|s| s.as_f64()).filter(|s| *s > 0.0).unwrap_or(1.0);
        Self::new(pos, deg, scale)
    }
    pub fn point(&self, p: DVec3) -> DVec3 {
        self.pos + self.rot * (p * self.scale)
    }
    /// Erst `inner`, dann dieses: Lage eines Prefabs, das in einem anderen steht
    pub fn then(&self, inner: &Spot) -> Self {
        let deg = if self.upright() && inner.upright() {
            [self.deg[0] + inner.deg[0], 0.0, 0.0]
        } else {
            degrees(self.rot * inner.rot)
        };
        Self::new(self.point(inner.pos), deg, self.scale * inner.scale)
    }
    /// Aus der Welt hinein
    pub fn inverse(&self) -> Self {
        let deg = if self.upright() { [-self.deg[0], 0.0, 0.0] } else { degrees(self.rot.inverse()) };
        Self::new(self.rot.inverse() * -self.pos / self.scale, deg, 1.0 / self.scale)
    }
    pub fn is_still(&self) -> bool {
        *self == Self::default()
    }
    /// Nur um die Hochachse gedreht
    fn upright(&self) -> bool {
        self.deg[1] == 0.0 && self.deg[2] == 0.0
    }
    fn turns(&self) -> bool {
        self.rot != DQuat::IDENTITY
    }
    /// Eine Richtung in den Achsen der Welt: Was nach unten zieht, zieht auch in einem gekippten Prefab nach unten
    fn level(&self, v: DVec3) -> DVec3 {
        DQuat::from_rotation_y(self.deg[0].to_radians()) * v
    }
    fn degrees(&self, r: [f64; 3]) -> Value {
        if self.upright() {
            return json!([round(r[0] + self.deg[0]), r[1], r[2]]);
        }
        json!(degrees(self.rot * turn(r)).map(round))
    }
    /// `[x, z]` oder `[x, z, radius]`, auch in Listen
    fn flat(&self, v: &Value) -> Value {
        let Some(a) = v.as_array() else { return v.clone() };
        if a.iter().any(|x| x.is_array()) || a.len() < 2 {
            return a.iter().map(|x| self.flat(x)).collect();
        }
        let n = |i: usize| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let q = self.pos + self.level(DVec3::new(n(0), 0.0, n(1))) * self.scale;
        let mut out = vec![json!(round(q.x)), json!(round(q.z))];
        out.extend(a.get(2).map(|_| json!(round(n(2) * self.scale))));
        out.into()
    }
}

impl Project {
    /// Ein Ding dorthin bringen, wo es stünde, wenn ein Prefab in dieser Lage es enthielte. Was an einem anderen Ding
    /// hängt, bleibt daran
    pub fn carry(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        if s.is_still() {
            return Ok(());
        }
        let key = self.block(id).map(|b| b.key.clone()).unwrap_or_default();
        self.edit("Move", |p| match key.as_str() {
            "entity" | "place" | "prefab" => {
                let rows: Vec<Item> = p.rows(id).into_iter().map(|r| Item::row(id, r)).collect();
                let all = if key == "place" || !rows.is_empty() { rows } else { vec![id.into()] };
                all.into_iter().try_for_each(|i| p.carry_body(i, s, "scale"))?;
                // Orte in der Welt, die das Ding nur nennt
                ["light.target", "rope.end"].into_iter().try_for_each(|k| p.carry_known(id, k, s))
            }
            "cloth" => {
                p.carry_body(id.into(), s, "scale")?;
                p.grow_each(id, "pin", &[("radius", PinDesc::default().radius)], s)
            }
            "volume" => {
                p.carry_body(id.into(), s, "size")?;
                for k in ["wind", "gravity"].into_iter().filter(|_| s.turns()) {
                    if let Some(v) = p.get(id, k).as_ref().and_then(vec3) {
                        p.set(id, k, short(s.level(v)))?;
                    }
                }
                Ok(())
            }
            "light" => p.carry_light(id, s),
            "decal" => p.carry_decal(id, s),
            "water" => p.carry_water(id, s),
            "mist" => p.carry_body(id.into(), s, "size"),
            "indoor" | "zone" => {
                p.carry_point(id.into(), "pos", s)?;
                if key == "indoor" && s.turns() {
                    let old = p.value(id, "turn").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    p.set(id, "turn", json!(round(old + s.deg[0])))?;
                }
                p.grow(id.into(), &["size"], s)
            }
            "scatter" => p.carry_scatter(id, s),
            "joint" | "rope" => p.carry_link(id, s, key == "joint"),
            "vehicle" => {
                p.grow(id.into(), &["travel"], s)?;
                p.grow_each(id, "wheel", &[("at", 0.0), ("radius", WheelDesc::default().radius)], s)
            }
            _ => Ok(()),
        })
    }
    fn carry_point(&mut self, i: Item, key: &str, s: &Spot) -> Result<()> {
        let p = self.value(i, key).as_ref().and_then(vec3).unwrap_or_default();
        self.set(i, key, short(s.point(p)))
    }
    /// Ein Ort, der nur manchmal dasteht
    fn carry_known(&mut self, id: ThingId, key: &str, s: &Spot) -> Result<()> {
        if self.get(id, key).is_some() { self.carry_point(id.into(), key, s) } else { Ok(()) }
    }
    fn carry_body(&mut self, i: Item, s: &Spot, size: &str) -> Result<()> {
        self.carry_point(i, "pos", s)?;
        if s.turns() {
            let r = self.value(i, "rot").as_ref().and_then(angles).unwrap_or_default().to_array();
            self.set(i, "rot", s.degrees(r))?;
        }
        self.grow(i, &[size], s)
    }
    /// Zahlen vergrößern. Was die Engine selbst wählt, bleibt weg
    fn grow(&mut self, i: Item, keys: &[&str], s: &Spot) -> Result<()> {
        for k in keys.iter().filter(|_| s.scale != 1.0) {
            let one = if *k == "scale" { Some(json!(1)) } else { None };
            if let Some(v) = self.value(i, k).filter(|v| !v.is_null()).or(one) {
                self.set(i, k, times(&v, s.scale))?;
            }
        }
        Ok(())
    }
    /// Dasselbe in jeder Tabelle einer Liste. Zu jedem Schlüssel gehört, was ohne ihn gilt
    fn grow_each(&mut self, id: ThingId, list: &str, keys: &[(&str, f32)], s: &Spot) -> Result<()> {
        let n = self.get(id, list).and_then(|v| Some(v.as_array()?.len())).unwrap_or(0);
        let all = (0..n).filter(|_| s.scale != 1.0).flat_map(|n| keys.iter().map(move |(k, usual)| (n, k, *usual)));
        for (n, k, usual) in all {
            let k = format!("{list}.{n}.{k}");
            if let Some(v) = self.get(id, &k).or_else(|| (usual != 0.0).then(|| json!(usual))) {
                self.set(id, &k, times(&v, s.scale))?;
            }
        }
        Ok(())
    }
    fn carry_light(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        self.carry_point(id.into(), "pos", s)?;
        self.carry_known(id, "target", s)?;
        // Eine Lampe nach allen Seiten hat keine Richtung
        let round_lamp = self.value(id, "kind").is_none_or(|k| k == "point" || k == "mesh");
        if s.turns() && (self.get(id, "dir").is_some() || !round_lamp) {
            let d = self.value(id, "dir").as_ref().and_then(vec3).unwrap_or(DVec3::NEG_Y);
            self.set(id, "dir", short(s.rot * d))?;
        }
        Ok(())
    }
    fn carry_decal(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        self.carry_point(id.into(), "pos", s)?;
        if s.turns() {
            let dir = self.value(id, "dir").as_ref().and_then(vec3).unwrap_or(DVec3::NEG_Y).as_vec3();
            let spin = self.value(id, "spin").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let old = DecalDesc { dir, spin, ..Default::default() };
            let new = old.moved(Vec3::ZERO, s.rot.as_quat(), 1.0);
            self.set(id, "dir", short(new.dir.as_dvec3()))?;
            self.set(id, "spin", json!((new.spin as f64 * 100.0).round() / 100.0))?;
        }
        self.grow(id.into(), &["size"], s)
    }
    /// Freie Enden stehen in der Welt, die an einem Ding zählen in dessen Achsen
    fn carry_link(&mut self, id: ThingId, s: &Spot, joint: bool) -> Result<()> {
        for (of, key) in if joint { [("a", "at"), ("b", "to")] } else { [("a", "from"), ("b", "to")] } {
            let held = self.get(id, of).is_some_and(|v| v.as_str().is_some_and(|n| !n.is_empty()));
            if held || joint && key == "at" {
                if self.get(id, key).is_some() {
                    self.grow(id.into(), &[key], s)?;
                }
            } else if !joint || self.get(id, key).is_some() {
                self.carry_point(id.into(), key, s)?;
            }
        }
        let sizes: &[&str] = if joint { &["length"] } else { &["link", "radius", "pair", "scale", "plank"] };
        self.grow(id.into(), sizes, s)
    }
    fn carry_scatter(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        let on = self.get(id, "on").is_some_and(|v| v.as_array().is_some_and(|a| !a.is_empty()));
        let c = self.value(id, "center").unwrap_or_default();
        if !on || self.get(id, "center").is_some() {
            self.set(id, "center", s.flat(&c))?;
        }
        for k in ["along", "areas", "path", "paths", "avoid"] {
            if let Some(v) = self.get(id, k) {
                self.set(id, k, s.flat(&v))?;
            }
        }
        if s.scale != 1.0 {
            for k in ["radius", "scale", "path_width", "row", "margin", "spacing"] {
                let v = self.value(id, k).unwrap_or(json!(0));
                self.set(id, k, times(&v, s.scale))?;
            }
        }
        Ok(())
    }
}
pub(super) fn turn(r: [f64; 3]) -> DQuat {
    let [y, x, z] = r.map(f64::to_radians);
    DQuat::from_euler(EulerRot::YXZ, y, x, z)
}
pub(super) fn degrees(q: DQuat) -> [f64; 3] {
    let (y, x, z) = q.to_euler(EulerRot::YXZ);
    [y, x, z].map(f64::to_degrees)
}
/// Ein Ort. In 2D stehen dort nur zwei Zahlen
pub(super) fn vec3(v: &Value) -> Option<DVec3> {
    let n = |i: usize| v.get(i)?.as_f64();
    Some(DVec3::new(n(0)?, n(1)?, n(2).unwrap_or(0.0)))
}
/// Drei Winkel, oder wie in 2D eine Zahl allein: um z
pub(super) fn angles(v: &Value) -> Option<DVec3> {
    v.as_f64().map(|z| DVec3::new(0.0, 0.0, z)).or_else(|| vec3(v))
}
pub(super) fn round(v: f64) -> f64 {
    (v * 1e4).round() / 1e4 + 0.0
}
pub(super) fn short(v: DVec3) -> Value {
    json!(v.to_array().map(round))
}
fn times(v: &Value, s: f64) -> Value {
    match v {
        Value::Array(a) => a.iter().map(|x| times(x, s)).collect(),
        v => json!(round(v.as_f64().unwrap_or(1.0) * s)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        for deg in [[30.0, 0.0, 0.0], [20.0, -40.0, 10.0]] {
            let s = Spot::new(DVec3::new(4.0, 1.0, -7.0), deg, 2.5);
            let p = DVec3::new(0.3, 2.0, -1.0);
            assert!(s.inverse().point(s.point(p)).distance(p) < 1e-9);
            let both = s.then(&s.inverse());
            assert!(both.pos.length() < 1e-9 && (both.scale - 1.0).abs() < 1e-12, "{both:?}");
            assert!((both.rot * p).distance(p) < 1e-9, "{both:?}");
        }
    }
}
