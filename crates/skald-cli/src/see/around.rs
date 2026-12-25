//! Die Umgebung einer Stelle: Boden, Wege, freie Plätze, was in der Nähe steht, woher Licht kommt.
use super::{
    name::{label, named},
    space::Space,
    tell::r1,
    walk::{Walk, Walker},
};
use glam::Vec3;
use serde_json::{Map, Value, json};
use skald_core::world::{Entity, World};
use skald_render::View;

/// So weit wird die Umgebung abgelaufen, in Metern
pub const FAR: f32 = 30.0;
const SIDES: [&str; 8] =
    ["ahead", "ahead right", "right", "behind right", "behind", "behind left", "left", "ahead left"];

/// Himmelsrichtung als Drehung der Figuren: 0 = −z, 90 = −x
pub fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}
/// Wo `to` liegt, wenn man bei `from` steht und in Richtung `yaw` blickt
pub fn side(from: Vec3, yaw: f32, to: Vec3) -> &'static str {
    let a = (yaw - yaw_of(to - from)).rem_euclid(std::f32::consts::TAU);
    SIDES[(a / std::f32::consts::FRAC_PI_4).round() as usize % 8]
}
fn p3(p: Vec3) -> [f64; 3] {
    [r1(p.x), r1(p.y), r1(p.z)]
}

/// `me` steht dort und zählt selbst nicht. `yaw`: Blick des Betrachters, darauf beziehen sich alle Richtungen
pub fn around(w: &World, s: &Space, v: &View, me: Option<&Entity>, at: Vec3, yaw: f32) -> Map<String, Value> {
    let who = me.and_then(|e| e.char.as_ref().map(|c| Walker::of(e.id, c, e.scale.x))).unwrap_or_default();
    let own = me.map_or(0, |e| e.id);
    let g = w.phys.footing(w.height.as_deref(), own).top(at.x, at.z, at.y + 0.5, 1e3);
    let walk = Walk::new(w, who, who.beside(w, at.with_y(g.y)), FAR);
    let mut out = Map::new();
    out.insert("of".into(), me.map_or_else(|| json!(p3(at)), |e| json!({"id": label(w, e), "pos": p3(e.pos)})));
    let ground = w.get(g.entity).map_or_else(|| "terrain".to_string(), |e| label(w, e));
    out.insert(
        "ground".into(),
        json!({"on": ground, "slope_deg": g.normal.y.clamp(0.0, 1.0).acos().to_degrees().round()}),
    );
    out.insert("walkable_m2".into(), walk.area().round().into());
    out.insert("way_m".into(), ways(walk.ways(yaw)).into());
    let empty: Vec<_> = walk
        .empty(s, 3)
        .into_iter()
        .map(|(p, r)| json!({"pos": p3(p), "radius": r1(r), "side": side(at, yaw, p), "dist": r1(p.distance(at))}))
        .collect();
    out.insert("empty".into(), empty.into());
    out.insert("near".into(), near(w, s, own, at, yaw).into());
    out.insert("light".into(), light(v, at, yaw));
    out
}
/// Wie weit man in jede Richtung kommt. Was gleich ist, steht nur einmal da
fn ways(all: [f32; 8]) -> String {
    let word = |d: f32| if d > FAR - 1.5 { format!("{FAR:.0}+") } else { format!("{d:.0}") };
    if all.iter().all(|d| word(*d) == word(all[0])) {
        return format!("{} in every direction", word(all[0]));
    }
    let row = |(n, d): (&&str, f32)| format!("{n} {}", word(d));
    SIDES.iter().zip(all).map(row).collect::<Vec<_>>().join(", ")
}
/// Die nächsten Dinge, Benanntes und Figuren zuerst. Abstand zählt bis zur Hülle
fn near(w: &World, s: &Space, own: u32, at: Vec3, yaw: f32) -> Vec<Value> {
    let mut all: Vec<(f32, &Entity)> = w
        .entities
        .iter()
        .filter(|e| e.visible && e.id != own && !e.model.is_empty())
        .filter(|e| s.body(e.id).is_none_or(|i| !s.bodies[i].land() && !s.bodies[i].soft))
        .filter(|e| e.attach.as_ref().is_none_or(|a| a.parent != own))
        .map(|e| {
            let d = s.body(e.id).map_or(e.pos.distance(at), |i| at.clamp(s.bodies[i].lo, s.bodies[i].hi).distance(at));
            (d, e)
        })
        .filter(|(d, _)| *d < FAR)
        .collect();
    let rank = |e: &Entity, d: f32| {
        if e.char.is_some() {
            d * 0.3
        } else if !named(e) {
            d
        } else {
            d * 0.5
        }
    };
    all.sort_by(|a, b| rank(a.1, a.0).total_cmp(&rank(b.1, b.0)).then(a.1.id.cmp(&b.1.id)));
    all.truncate(12);
    all.iter().map(|(d, e)| json!({"id": label(w, e), "dist": r1(*d), "side": side(at, yaw, e.pos)})).collect()
}
/// Sonne und die stärksten Lampen dieser Stelle
fn light(v: &View, at: Vec3, yaw: f32) -> Value {
    let mut out = Map::new();
    if v.env.sun_strength > 0.0 {
        let a = v.env.sun_angle.to_radians();
        let from = side(at, yaw, at + Vec3::new(a.cos(), 0.0, a.sin()));
        let what = if v.env.moon { "moon" } else { "sun" };
        out.insert(what.into(), json!({"from": from, "height_deg": v.env.sun_height, "strength": v.env.sun_strength}));
    }
    // Beleuchtungsstärke ohne Schatten, wie im Renderer mit dem Quadrat der Entfernung
    let power = |l: &skald_render::Lamp| {
        let to = at + Vec3::Y - l.pos;
        let d = to.length();
        let k = l.color.dot(Vec3::new(0.21, 0.72, 0.07)) / (d * d).max(0.25);
        let inside = l.cone.is_none_or(|c| to.angle_between(l.dir).to_degrees() < c[1]);
        if d < l.range && inside { k } else { 0.0 }
    };
    let mut lamps: Vec<_> = v.lights.iter().map(|l| (power(l), l)).filter(|l| l.0 > 0.01).collect();
    lamps.sort_by(|a, b| b.0.total_cmp(&a.0));
    if !lamps.is_empty() {
        let row = |(k, l): &(f32, &skald_render::Lamp)| {
            let p = l.pos;
            json!({"pos": p3(p), "side": side(at, yaw, p), "dist": r1(p.distance(at)), "strength": (*k as f64 * 100.0).round() / 100.0})
        };
        out.insert("lamps".into(), lamps.iter().take(3).map(row).collect());
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sides_follow_the_view() {
        let o = Vec3::ZERO;
        assert_eq!(
            (side(o, 0.0, Vec3::NEG_Z), side(o, 0.0, Vec3::X), side(o, 0.0, Vec3::Z)),
            ("ahead", "right", "behind")
        );
        // Blick nach −x: Norden (−z) liegt dann rechts
        let west = yaw_of(Vec3::NEG_X);
        assert_eq!((side(o, west, Vec3::NEG_X), side(o, west, Vec3::NEG_Z)), ("ahead", "right"));
    }
}
