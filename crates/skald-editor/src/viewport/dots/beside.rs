//! Punkte von Strecken und Landschaften: Zeilen eines Textes, Orte auf dem Boden, Radien und Stellen an der Strecke.
use super::{Dot, MOST, Means};
use crate::{beside, viewport::ways::Rows};
use glam::{Affine3A, Vec3};
use skald_core::world::World;
use skald_drive::track::Road;
use skald_edit::{Info, Project, Value};
use std::sync::Arc;

/// Knapp über dem Boden, sonst steckt der Griff zur Hälfte darin
const LIFT: f32 = 0.05;
/// Aus so vielen Pinselstrichen wird ein Teppich, den niemand einzeln zieht
const STROKES: usize = 60;

pub fn of(w: &World, p: &Project, i: &Info, road: Option<&Arc<Road>>) -> Vec<Dot> {
    let Some(v) = p.values(i.id) else { return vec![] };
    let mut out = vec![];
    let ground = |x: f32, z: f32| w.ground(x, z);
    let dot = |path: String, name: String, at: Vec3, means: Means| Dot {
        item: i.id.into(),
        path,
        name,
        axes: Affine3A::IDENTITY,
        at,
        flat: true,
        list: false,
        means,
    };
    if let Some(r) = Rows::of(i, v) {
        let all = r.points(v[r.key].as_str().unwrap_or_default());
        if r.name != "Stroke" || all.len() <= STROKES {
            for (k, q) in all.iter().enumerate() {
                let g = ground(q.x, q.z);
                let y = q.y.map_or(g + LIFT, |y| if r.above { g + y } else { y });
                let means = Means::Row(r.clone(), q.line);
                let d = dot(format!("{}.{}", r.key, q.line), String::new(), Vec3::new(q.x, y, q.z), means);
                out.push(Dot { name: format!("{} {}", r.name, k + 1), flat: q.y.is_none(), list: true, ..d });
            }
        }
    }
    if beside::land(i) {
        let on = |v: &Value| flat(v).map(|q| Vec3::new(q.x, ground(q.x, q.z) + LIFT, q.z));
        for (key, name) in [("at", "Middle"), ("where.at", "Middle of the area"), ("from", "Spring"), ("to", "Mouth")] {
            if let Some(at) = get(v, key).and_then(on) {
                out.push(dot(key.into(), name.into(), at, Means::Point));
            }
        }
        for (key, name) in [("via", "Passes"), ("area", "Corner"), ("where.area", "Corner")] {
            for (k, at) in get(v, key).and_then(|v| v.as_array()).into_iter().flatten().enumerate() {
                if let Some(at) = on(at) {
                    let d = dot(format!("{key}.{k}"), format!("{name} {}", k + 1), at, Means::Point);
                    out.push(Dot { list: true, ..d });
                }
            }
        }
        for (key, mid) in [("radius", "at"), ("where.radius", "where.at")] {
            let r = get(v, key).and_then(|r| r.as_f64()).filter(|r| *r > 0.0);
            if let (Some(r), Some(m)) = (r, get(v, mid).and_then(flat)) {
                let at = m + Vec3::X * r as f32;
                let at = at.with_y(ground(at.x, at.z) + LIFT);
                out.push(dot(key.into(), "Radius".into(), at, Means::Reach(m)));
            }
        }
    } else if let Some(r) = road {
        let keys: &[(&str, &str)] = match i.key.as_str() {
            // `from = "auto"` hat keine Stelle
            _ if v["from"].is_string() => &[],
            "" => &[("start", "Start line")],
            "kerb" | "wall" | "patch" => &[("from", "Begins"), ("to", "Ends")],
            _ => &[],
        };
        for (key, name) in keys {
            let Some(m) = v.get(*key).map_or(Some(0.0), |m| m.as_f64()) else { continue };
            let at = r.pose(turned(r, m as f32), 0.0).0 + Vec3::Y * LIFT;
            out.push(dot((*key).into(), (*name).into(), at, Means::Along(r.clone())));
        }
    }
    out.truncate(MOST);
    out
}
/// Meter in der Datei und auf der Straße: Eine umgekehrte Strecke zählt vom anderen Ende
pub fn turned(r: &Road, s: f32) -> f32 {
    if r.desc.reverse { r.len - s } else { s }
}
/// `where.at` und Ähnliches
pub fn get<'v>(v: &'v Value, path: &str) -> Option<&'v Value> {
    path.split('.').try_fold(v, |v, k| v.get(k))
}
/// x und z
pub fn flat(v: &Value) -> Option<Vec3> {
    let n = |k: usize| v.get(k)?.as_f64().map(|n| n as f32);
    Some(Vec3::new(n(0)?, 0.0, n(1)?))
}
