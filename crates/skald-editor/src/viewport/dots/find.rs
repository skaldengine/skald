//! Welche Punkte die Dinge einer Szene haben.
use super::{Dot, MOST, Means, beside};
use crate::pose;
use glam::{Affine3A, Quat, Vec3};
use skald_core::world::World;
use skald_drive::track::Road;
use skald_edit::{Item, Kind, Project, ThingKind, Value};
use std::sync::Arc;

/// Achsen eines Dings oder Knochens, `None`: gibt es nicht. Leer ist die Welt
pub fn axes(w: &World, name: &str) -> Option<Affine3A> {
    let (p, q) = w.end_at(w.end(name).ok()?)?;
    Some(Affine3A::from_rotation_translation(q, p))
}
/// Wo etwas ohne eigenen Ort steht: ein Gelenk an seinem Drehpunkt, ein Wagen an seinem Kasten
pub fn middle(w: &World, p: &Project, i: Item, kind: ThingKind) -> Option<Vec3> {
    let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let point = |k: &str| p.value(i, k).as_ref().and_then(pose::vec3).unwrap_or_default();
    match kind {
        ThingKind::Joint => Some(axes(w, &word("a"))?.transform_point3(point("at"))),
        ThingKind::Vehicle => Some(axes(w, &word("body"))?.translation.into()),
        ThingKind::Rope => {
            let end = |of: &str, at: &str| Some(axes(w, &word(of))?.transform_point3(point(at)));
            Some(end("a", "from")?.lerp(end("b", "to")?, 0.5))
        }
        ThingKind::Water => {
            let all = p.get(i, "path")?;
            let all = all.as_array()?;
            read(all.get(all.len() / 2)?)
        }
        _ => None,
    }
}
/// Drei Zahlen, auch wenn dahinter noch eine Breite steht
fn read(v: &Value) -> Option<Vec3> {
    let n = |i: usize| v[i].as_f64().map(|v| v as f32);
    Some(Vec3::new(n(0)?, n(1)?, n(2)?))
}

/// Alle Punkte dieses Dings. `road`: die Strecke der Szene, wenn eine ihrer Tabellen gewählt ist
pub fn of(w: &World, p: &Project, i: Item, road: Option<&Arc<Road>>) -> Vec<Dot> {
    let Some(info) = p.info(i.thing) else { return vec![] };
    if crate::beside::is(&info) {
        return beside::of(w, p, &info, road);
    }
    let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let mut out = vec![];
    let mut put = |path: String, name: String, axes: Option<Affine3A>, own: Option<Vec3>, flat: bool, list: bool| {
        let (Some(axes), Some(own)) = (axes, own) else { return };
        let mut at = axes.transform_point3(own);
        if flat {
            at.y = w.ground(at.x, at.z) + 0.05;
        }
        out.push(Dot { item: i, path, name, axes, at, flat, list, means: Means::Point });
    };
    let world = Some(Affine3A::IDENTITY);
    let get = |k: &str| p.get(i, k).as_ref().and_then(pose::vec3);
    let list = |k: &str| p.get(i, k).and_then(|v| v.as_array().cloned()).unwrap_or_default();
    match info.kind {
        Kind::Thing(ThingKind::Rope) => {
            put("from".into(), "Start".into(), axes(w, &word("a")), get("from").or(Some(Vec3::ZERO)), false, false);
            put("to".into(), "End".into(), axes(w, &word("b")), get("to").or(Some(Vec3::ZERO)), false, false);
        }
        Kind::Thing(ThingKind::Joint) => {
            put("at".into(), "Pivot".into(), axes(w, &word("a")), get("at").or(Some(Vec3::ZERO)), false, false);
            put("to".into(), "Other end".into(), axes(w, &word("b")), get("to"), false, false);
        }
        Kind::Thing(ThingKind::Vehicle) => {
            for (k, v) in list("wheel").iter().enumerate() {
                let at = pose::vec3(&v["at"]).or(Some(Vec3::ZERO));
                put(format!("wheel.{k}.at"), format!("Wheel {}", k + 1), axes(w, &word("body")), at, false, false);
            }
        }
        Kind::Thing(ThingKind::Cloth) => {
            let own = pose::get(p, i).map(|x| x.matrix());
            for (k, v) in list("pin").iter().enumerate().filter(|(_, v)| v["edge"].as_str().is_none_or(str::is_empty)) {
                let at = pose::vec3(&v["at"]).or(Some(Vec3::ZERO));
                put(format!("pin.{k}.at"), format!("Fastening {}", k + 1), own, at, false, false);
            }
        }
        Kind::Thing(ThingKind::Water) => {
            for (k, v) in list("path").iter().enumerate() {
                put(format!("path.{k}"), format!("Point {}", k + 1), world, read(v), false, true);
            }
        }
        Kind::Thing(ThingKind::Scatter) => {
            for (key, name) in [("along", "Along"), ("path", "Path"), ("avoid", "Keep free")] {
                for (k, v) in list(key).iter().enumerate() {
                    let at = v[0].as_f64().zip(v[1].as_f64());
                    let at = at.map(|(x, z)| Vec3::new(x as f32, 0.0, z as f32));
                    put(format!("{key}.{k}"), format!("{name} {}", k + 1), world, at, true, true);
                }
            }
        }
        Kind::Thing(ThingKind::Light) if get("target").is_some() => {
            put("target".into(), "Points at".into(), world, get("target"), false, false)
        }
        Kind::Thing(ThingKind::Light | ThingKind::Decal)
            if info.key == "decal" || shines_one_way(&word("kind")) && !w.is_flat() =>
        {
            // Der Punkt sitzt an der Spitze der Richtung, gemessen ab dem Ding
            let from = p.value(i, "pos").as_ref().and_then(pose::vec3).map(Affine3A::from_translation);
            let name = if info.key == "decal" { "Thrown towards" } else { "Shines towards" };
            put("dir".into(), name.into(), from, p.value(i, "dir").as_ref().and_then(pose::vec3), false, false);
        }
        Kind::Table if info.key == "camera" => {
            put("pos".into(), "Camera".into(), world, get("pos"), false, false);
            put("target".into(), "Looks at".into(), world, get("target"), false, false);
        }
        _ => {}
    }
    out.truncate(MOST);
    out
}

/// Lampen, die nicht in alle Richtungen leuchten
fn shines_one_way(kind: &str) -> bool {
    matches!(kind, "spot" | "rect" | "disc" | "tube")
}
/// Achse eines Gelenks und seine zwei Richtungen quer dazu
pub fn across(axis: Vec3) -> (Vec3, Vec3) {
    let q = Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y));
    (q * Vec3::X, q * Vec3::Z)
}
