//! Lage eines Dings im Text: lesen, verschieben und zurückschreiben, für jede Art auf ihre Weise.
mod decal;

pub use decal::onto;

use crate::edits::objects;
use anyhow::Result;
use glam::{Affine3A, EulerRot, Quat, Vec3};
use skald_edit::{Item, Kind, Project, ThingKind, Value, json};

/// Was von der Lage diese Art überhaupt hat
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Can {
    pub turn: bool,
    pub scale: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    /// `pos.y` zählt ab dem Boden
    pub ground: bool,
}
impl Pose {
    pub fn matrix(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(self.scale, self.rot, self.pos)
    }
}

/// Gemeinsame Bewegung einer Auswahl: um einen Punkt drehen und vergrößern, dann verschieben
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Change {
    pub pivot: Vec3,
    /// Achsen, entlang denen `scale` gilt
    pub axes: Quat,
    pub shift: Vec3,
    pub turn: Quat,
    pub scale: Vec3,
}
impl Change {
    pub fn at(pivot: Vec3, axes: Quat) -> Self {
        Self { pivot, axes, shift: Vec3::ZERO, turn: Quat::IDENTITY, scale: Vec3::ONE }
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        let own = self.axes.inverse() * (p - self.pivot);
        self.pivot + self.shift + self.turn * (self.axes * (own * self.scale))
    }
    pub fn pose(&self, p: &Pose) -> Pose {
        let rot = (self.turn * p.rot).normalize();
        Pose { pos: self.point(p.pos), rot, scale: p.scale * self.scale, ground: p.ground }
    }
    pub fn is_none(&self) -> bool {
        let still = self.shift.abs_diff_eq(Vec3::ZERO, 1e-5) && self.scale.abs_diff_eq(Vec3::ONE, 1e-5);
        still && self.turn.abs_diff_eq(Quat::IDENTITY, 1e-6)
    }
}

/// Weg zum Ort und was sich sonst noch ändern lässt
fn spot(p: &Project, i: Item) -> Option<(&'static str, Can)> {
    let sort = p.sort(i.thing)?;
    let can = |turn, scale| Can { turn, scale };
    Some(match sort.kind {
        Kind::Thing(ThingKind::Entity | ThingKind::Prefab) => ("pos", can(true, true)),
        Kind::Thing(ThingKind::Place) if i.row.is_some() => ("pos", can(true, true)),
        Kind::Thing(ThingKind::Cloth | ThingKind::Volume | ThingKind::Decal) => ("pos", can(true, true)),
        // Seine Enden bewegen sich gemeinsam. Wo es an einem Ding hängt, führt das Ding
        Kind::Thing(ThingKind::Rope) if ["a", "b"].iter().all(|k| p.get(i, k).is_none()) => ("from", can(true, true)),
        Kind::Thing(ThingKind::Light | ThingKind::Zone) => ("pos", can(false, false)),
        Kind::Thing(ThingKind::Mist | ThingKind::Indoor) => ("pos", can(false, true)),
        Kind::Thing(ThingKind::Water) if p.get(i, "path").is_none() => ("pos", can(false, true)),
        Kind::Thing(ThingKind::Scatter) => ("center", can(false, true)),
        Kind::Table if sort.key == "fire" => ("pos", can(false, false)),
        _ => return None,
    })
}
pub fn can(p: &Project, i: Item) -> Option<Can> {
    if objects::is_object(p, i) {
        return objects::can_place(p, i);
    }
    spot(p, i).map(|s| s.1)
}
pub fn vec3(v: &Value) -> Option<Vec3> {
    let n = |i: usize| v.get(i)?.as_f64().map(|v| v as f32);
    match v.as_array()?.len() {
        2 => Some(Vec3::new(n(0)?, 0.0, n(1)?)),
        3 => Some(Vec3::new(n(0)?, n(1)?, n(2)?)),
        _ => None,
    }
}
/// Steht es in einer 2D-Szene? Dort hat sein Ort zwei Zahlen
fn is_flat(p: &Project, i: Item) -> bool {
    p.value(i, "pos").is_some_and(|v| v.as_array().is_some_and(|v| v.len() == 2))
}
fn scale(p: &Project, i: Item) -> Vec3 {
    let v = p.value(i, "scale").unwrap_or_default();
    if let (Some([x, y]), true) = (v.as_array().map(|v| &v[..]), is_flat(p, i)) {
        return Vec3::new(x.as_f64().unwrap_or(1.0) as f32, y.as_f64().unwrap_or(1.0) as f32, 1.0);
    }
    v.as_f64().map_or_else(|| vec3(&v).unwrap_or(Vec3::ONE), |s| Vec3::splat(s as f32))
}
/// Winkel um y, x und z. In 2D steht nur der letzte da
fn angles(p: &Project, i: Item) -> Vec3 {
    let v = p.value(i, "rot").unwrap_or_default();
    v.as_f64().map_or_else(|| vec3(&v).unwrap_or_default(), |z| Vec3::new(0.0, 0.0, z as f32))
}
/// `None`, wenn es an keinem bestimmten Ort steht
pub fn get(p: &Project, i: Item) -> Option<Pose> {
    if objects::is_object(p, i) {
        return objects::get_place(p, i);
    }
    let (at, can) = spot(p, i)?;
    let flat = at == "pos" && is_flat(p, i);
    let mut pos = vec3(&p.value(i, at)?).map(|v| if flat { Vec3::new(v.x, v.z, 0.0) } else { v })?;
    let kind = p.sort(i.thing)?.kind;
    if at == "from" {
        pos = pos.lerp(vec3(&p.value(i, "to")?)?, 0.5);
    }
    let r = if can.turn { angles(p, i) } else { Vec3::ZERO };
    // Ein Innenraum dreht sich nur um die Hochachse
    let turn = if kind == Kind::Thing(ThingKind::Indoor) { p.value(i, "turn") } else { None };
    let r = turn.and_then(|t| t.as_f64()).map_or(r, |t| Vec3::X * t as f32);
    let rot = match kind {
        Kind::Thing(ThingKind::Decal) => decal::turn(p, i),
        _ => Quat::from_euler(EulerRot::YXZ, r.x.to_radians(), r.y.to_radians(), r.z.to_radians()),
    };
    let whole = matches!(kind, Kind::Thing(ThingKind::Entity | ThingKind::Prefab | ThingKind::Place));
    let sized = whole || kind == Kind::Thing(ThingKind::Cloth);
    let ground = whole && p.value(i.thing, "ground").is_some_and(|v| v == true);
    Some(Pose { pos, rot, scale: if sized { scale(p, i) } else { Vec3::ONE }, ground })
}
/// Winkel, wie sie im Text stehen: um y, x, z. Von mehreren gleichwertigen der, der `old` am nächsten liegt
pub fn degrees(q: Quat, old: Vec3) -> Vec3 {
    let (y, x, z) = q.to_euler(EulerRot::YXZ);
    let near = |v: f32, o: f32| {
        let v = v.to_degrees();
        v + ((o - v) / 360.0).round() * 360.0
    };
    let a = Vec3::new(near(y, old.x), near(x, old.y), near(z, old.z));
    let flip = |v: f32| v + std::f32::consts::PI;
    let b = Vec3::new(near(flip(y), old.x), near(std::f32::consts::PI - x, old.y), near(flip(z), old.z));
    if a.distance_squared(old) <= b.distance_squared(old) { a } else { b }
}
/// Nicht mehr Stellen, als man sieht: Millimeter, Hundertstel Grad
pub fn round(v: Vec3, n: f32) -> Value {
    let r = |v: f32| ((v * n).round() / n + 0.0) as f64;
    let tidy = |v: f32| (r(v) * n as f64).round() / n as f64;
    json!([tidy(v.x), tidy(v.y), tidy(v.z)])
}

/// Ding im Text um `by` bewegen, `from` war seine Lage davor. `ground(x, z)`: Höhe des Bodens in der Welt
pub fn apply(p: &mut Project, i: Item, from: &Pose, by: &Change, ground: &dyn Fn(f32, f32) -> f32) -> Result<()> {
    if objects::is_object(p, i) {
        return objects::apply_place(p, i, from, by, ground);
    }
    let Some((at, can)) = spot(p, i) else { return Ok(()) };
    let kind = p.sort(i.thing).map(|x| x.kind);
    if at == "from" {
        let ends = ["from", "to"].map(|k| (k, p.value(i, k).as_ref().and_then(vec3).unwrap_or_default()));
        return ends.into_iter().try_for_each(|(k, v)| p.set(i, k, round(by.point(v), 1000.0)));
    }
    let lift = |v: Vec3| if from.ground { ground(v.x, v.z) } else { 0.0 };
    let world = from.pos + Vec3::Y * lift(from.pos);
    let mut pos = by.point(world);
    if from.ground {
        pos.y -= ground(pos.x, pos.z);
    }
    let (v, flat) = (round(pos, 1000.0), at == "pos" && is_flat(p, i));
    p.set(
        i,
        at,
        if at == "center" {
            json!([v[0], v[2]])
        } else if flat {
            json!([v[0], v[1]])
        } else {
            v
        },
    )?;
    if can.turn && !by.turn.abs_diff_eq(Quat::IDENTITY, 1e-6) {
        if kind == Some(Kind::Thing(ThingKind::Decal)) {
            decal::write(p, i, (by.turn * from.rot).normalize())?;
            return if can.scale && by.scale != Vec3::ONE { grow(p, i, kind, from, by.scale) } else { Ok(()) };
        }
        let old = angles(p, i);
        let mut r = round(degrees((by.turn * from.rot).normalize(), old), 100.0);
        p.set(i, "rot", if flat && i.row.is_none() { r[2].take() } else { r })?;
    }
    if can.scale && !by.scale.abs_diff_eq(Vec3::ONE, 1e-5) {
        grow(p, i, kind, from, by.scale)?;
    }
    Ok(())
}
/// Vergrößern. `s` gilt in den Achsen des Dings, siehe Griffe
fn grow(p: &mut Project, i: Item, kind: Option<Kind>, from: &Pose, s: Vec3) -> Result<()> {
    match kind {
        Some(Kind::Thing(ThingKind::Mist | ThingKind::Indoor | ThingKind::Decal)) => {
            let old = p.value(i, "size").as_ref().and_then(vec3).unwrap_or(Vec3::ONE);
            p.set(i, "size", round(old * s, 100.0))
        }
        Some(Kind::Thing(ThingKind::Volume)) => {
            let old = p.value(i, "size").and_then(|v| v.as_array().cloned()).unwrap_or_default();
            let ball = old.len() == 1;
            let by = |k: usize| if ball { s.max_element() } else { s[k.min(2)] };
            let n = |k: usize, v: &Value| (v.as_f64().unwrap_or(1.0) * by(k) as f64 * 100.0).round() / 100.0;
            let new: Vec<f64> = old.iter().enumerate().map(|(k, v)| n(k, v)).collect();
            p.set(i, "size", json!(new))
        }
        Some(Kind::Thing(ThingKind::Water)) => pair(p, i, "size", s.x, s.z),
        Some(Kind::Thing(ThingKind::Scatter)) => pair(p, i, "radius", s.x, s.x),
        _ => {
            let n = from.scale * s;
            if is_flat(p, i) && i.row.is_none() && (n.x - n.y).abs() > 1e-4 * n.x.abs() {
                let v = round(n, 1000.0);
                return p.set(i, "scale", json!([v[0], v[1]]));
            }
            let even = (n.x - n.y).abs() < 1e-4 * n.x.abs() && (n.x - n.z).abs() < 1e-4 * n.x.abs();
            let one = (n.x as f64 * 1000.0).round() / 1000.0;
            // Prefabs und Tücher kennen nur eine Größe für alles
            let single = even || matches!(kind, Some(Kind::Thing(ThingKind::Prefab | ThingKind::Cloth)));
            p.set(i, "scale", if single { json!(one) } else { round(n, 1000.0) })
        }
    }
}
fn pair(p: &mut Project, i: Item, key: &str, a: f32, b: f32) -> Result<()> {
    let old = p.value(i, key).unwrap_or_default();
    let n = |k: usize, f: f32| (old[k].as_f64().unwrap_or(1.0) * f as f64 * 100.0).round() / 100.0;
    p.set(i, key, json!([n(0, a), n(1, b)]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angles_stay_close_to_what_was_written() {
        let q = |v: Vec3| Quat::from_euler(EulerRot::YXZ, v.x.to_radians(), v.y.to_radians(), v.z.to_radians());
        for v in [Vec3::new(270.0, 0.0, 0.0), Vec3::new(-30.0, 100.0, 12.0), Vec3::new(400.0, 5.0, -170.0)] {
            assert!(degrees(q(v), v).distance(v) < 0.02, "{v} {}", degrees(q(v), v));
        }
        let turned = degrees(q(Vec3::new(280.0, 0.0, 0.0)), Vec3::new(270.0, 0.0, 0.0));
        assert!(turned.distance(Vec3::new(280.0, 0.0, 0.0)) < 0.02);
    }
    #[test]
    fn numbers_are_short() {
        assert_eq!(round(Vec3::new(0.1 + 0.2, -0.0001, 7.0), 1000.0).to_string(), "[0.3,0.0,7.0]");
    }
}
