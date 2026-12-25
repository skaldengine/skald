//! Was um eine Figur in 2D herum liegt: worauf sie steht, wie weit es zu beiden Seiten geht, Lücken und Stufen, was in
//! der Nähe ist. Richtungen sind links, rechts, oben und unten.
use super::middle;
use crate::see::{
    name::{label, named},
    tell::r1,
};
use glam::Vec2;
use serde_json::{Map, Value, json};
use skald_core::world::{Entity, World};

/// So weit wird gemessen, in Metern
const FAR: f32 = 20.0;

pub fn around(w: &World, me: Option<&Entity>, at: Vec2) -> Map<String, Value> {
    let mut out = Map::new();
    let own = me.map_or(0, |e| e.id);
    out.insert(
        "of".into(),
        me.map_or_else(
            || json!([r1(at.x), r1(at.y)]),
            |e| json!({"id": label(w, e), "pos": [r1(e.pos.x), r1(e.pos.y)]}),
        ),
    );
    let mid = me.and_then(middle).map_or(at + Vec2::new(0.0, 0.5), |b| b.0);
    let half = me.and_then(middle).map_or(Vec2::new(0.3, 0.5), |b| b.1);
    let ray = |from: Vec2, dir: Vec2| w.ray2(from, dir, FAR, own);
    let word =
        |d: Option<f32>, less: f32| d.map_or_else(|| format!("{FAR:.0}+"), |d| r1((d - less).max(0.0)).to_string());
    let free = |dir: Vec2| word(ray(mid, dir).map(|h| h.2), half.dot(dir.abs()));
    let sides = [("left", Vec2::NEG_X), ("right", Vec2::X), ("up", Vec2::Y), ("down", Vec2::NEG_Y)];
    let text = sides.map(|(n, d)| format!("{n} {}", free(d))).join(", ");
    out.insert("free_m".into(), text.into());
    let gravity = w.flat.as_ref().map_or(0.0, |p| p.desc.canvas.gravity);
    if gravity > 0.0 {
        let ground = ray(mid, Vec2::NEG_Y);
        let on = ground.map_or("nothing below".to_string(), |h| w.get(h.3).map_or("map".to_string(), |e| label(w, e)));
        out.insert("ground".into(), json!({"on": on, "tile": tile(w, mid, half)}));
        if let Some(g) = ground {
            let y = g.0.y;
            for (name, dir) in [("ground_left", -1.0), ("ground_right", 1.0)] {
                out.insert(name.into(), profile(w, Vec2::new(mid.x, y), dir, own).into());
            }
        }
    }
    out.insert("near".into(), near(w, own, mid).into());
    out
}
fn tile(w: &World, mid: Vec2, half: Vec2) -> Value {
    let p = mid - Vec2::new(0.0, half.y + 0.1);
    let name = w.flat.as_ref().and_then(|f| {
        f.grounds().find_map(|m| {
            let (x, y) = m.map.find(p);
            m.map.name_at(x, y).map(str::to_string)
        })
    });
    name.into()
}
/// Der Boden in eine Richtung, Meter für Meter: `flat 4, up 1 at 4, gap 3 wide at 9`
fn profile(w: &World, from: Vec2, dir: f32, own: u32) -> String {
    const STEP: f32 = 0.25;
    let (mut y, mut gap, mut out) = (from.y, None::<f32>, vec![]);
    for i in 1..=(FAR / STEP) as usize {
        let d = i as f32 * STEP;
        let x = from.x + dir * d;
        // Von drei Metern darüber: So hoch ist noch eine Stufe, darüber eine Wand
        let hit = w.ray2(Vec2::new(x, y + 3.0), Vec2::NEG_Y, 7.0, own).filter(|h| h.2 > 1e-3);
        let inside = w.ray2(Vec2::new(x, y + 3.0), Vec2::NEG_Y, 7.0, own).is_some_and(|h| h.2 <= 1e-3);
        if inside {
            out.push(format!("wall at {}", r1(d)));
            return out.join(", ");
        }
        match (hit, gap) {
            (Some(h), g) => {
                if let Some(a) = g {
                    out.push(format!("gap {} wide at {}", r1(d - a), r1(a)));
                    gap = None;
                }
                let up = h.0.y - y;
                if up.abs() > 0.3 {
                    out.push(format!("{} {} at {}", if up > 0.0 { "up" } else { "down" }, r1(up.abs()), r1(d)));
                }
                y = h.0.y;
            }
            (None, None) => gap = Some(d),
            _ => {}
        }
        if out.len() >= 5 {
            break;
        }
    }
    if let Some(a) = gap {
        out.push(format!("nothing from {} on", r1(a)));
    }
    if out.is_empty() { "flat".into() } else { out.join(", ") }
}
fn side(d: Vec2) -> &'static str {
    match (d.x.abs() > d.y.abs() * 2.0, d.y.abs() > d.x.abs() * 2.0) {
        (true, _) => ["left", "right"][(d.x > 0.0) as usize],
        (_, true) => ["below", "above"][(d.y > 0.0) as usize],
        _ => [["below left", "below right"], ["above left", "above right"]][(d.y > 0.0) as usize][(d.x > 0.0) as usize],
    }
}
/// Benanntes und alles mit einem Körper, das Nächste zuerst
fn near(w: &World, own: u32, at: Vec2) -> Vec<Value> {
    let some = |e: &&Entity| e.id != own && e.visible && (named(e) || e.box2().is_some());
    let mut all: Vec<_> = w
        .entities
        .iter()
        .filter(some)
        .map(|e| (middle(e).map_or(e.pos.truncate(), |b| b.0) - at, e))
        .filter(|(d, _)| d.length() < FAR)
        .collect();
    all.sort_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()));
    all.iter().take(12).map(|(d, e)| json!({"id": label(w, e), "side": side(*d), "dist": r1(d.length())})).collect()
}
