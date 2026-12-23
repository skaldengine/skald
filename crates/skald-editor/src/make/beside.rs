//! Neues in der Landschaft und an der Strecke der Szene: Straßen, Flüsse, Berge, Gegenden, Kerbs und Wände.
use super::{new, run};
use crate::{action::Action, beside, editor::Cx, theme::icons, viewport, viewport::short};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_edit::{ThingId, Value, json};
use std::collections::HashSet;

const LAND: &str = "Create/Landscape";
const TRACK: &str = "Create/Race track";

pub const ACTIONS: &[Action] = &[
    new("make.road", "Road", LAND, icons::ROAD_HORIZON, |cx| run(cx, "Create a road", |cx| spline(cx, "road"))),
    new("make.path", "Path", LAND, icons::PATH, |cx| run(cx, "Create a path", |cx| spline(cx, "path"))),
    new("make.stream", "River with its own valley", LAND, icons::WAVES, |cx| {
        layer(cx, "river", |a, b, _| json!({ "kind": "river", "from": xz(a), "to": xz(b) }))
    }),
    new("make.lake", "Lake", LAND, icons::SWIMMING_POOL, |cx| {
        layer(cx, "lake", |_, _, m| json!({ "kind": "lake", "at": xz(m), "radius": 40, "depth": 6 }))
    }),
    new("make.peak", "Mountain", LAND, icons::MOUNTAINS, |cx| {
        layer(cx, "peak", |_, _, m| json!({ "kind": "peak", "at": xz(m), "radius": 200, "height": 90 }))
    }),
    new("make.plateau", "Even ground, for a village or a clearing", LAND, icons::STACK_SIMPLE, |cx| {
        layer(cx, "plateau", |_, _, m| json!({ "kind": "plateau", "at": xz(m), "radius": 40, "soft": 25 }))
    }),
    new("make.valley", "Valley", LAND, icons::WAVE_SAWTOOTH, |cx| {
        layer(cx, "valley", |a, b, m| json!({ "kind": "valley", "rows": rows(&[a, m, b]), "width": 60, "depth": 15 }))
    }),
    new("make.cliff", "Cliff", LAND, icons::STAIRS, |cx| {
        layer(cx, "cliff", |a, b, m| json!({ "kind": "cliff", "rows": rows(&[a, m, b]), "height": 20 }))
    }),
    new("make.cave", "Cave", LAND, icons::CIRCLE_DASHED, |cx| run(cx, "Create a cave", cave)),
    new("make.region", "Region with its own name, mood and weather", LAND, icons::MAP_TRIFOLD, |cx| {
        run(cx, "Create a region", |cx| {
            let m = viewport::ahead(cx);
            let name = free(cx, "region");
            land(cx, "region", json!({ "name": name, "where": { "at": xz(m), "radius": 80 } }))
        })
    }),
    new("make.kerb", "Kerb", TRACK, icons::PATH, |cx| track(cx, "kerb", 20.0, json!({ "side": "right" }))),
    new("make.rail", "Wall or rail", TRACK, icons::WALL, |cx| {
        track(cx, "wall", 50.0, json!({ "side": "right", "gap": 4, "kind": "rail" }))
    }),
    new("make.runoff", "Gravel or tarmac beside the road", TRACK, icons::POLYGON, |cx| {
        track(cx, "patch", 30.0, json!({ "side": "right", "width": 8, "surface": "gravel" }))
    }),
];

/// x und z auf Dezimeter
fn xz(p: Vec3) -> Value {
    let r = |v: f32| (v as f64 * 10.0).round() / 10.0;
    json!([r(p.x), r(p.z)])
}
/// Punkte als Text, jeder in seiner Zeile
fn rows(all: &[Vec3]) -> String {
    let tenth = |v: f32| short((v * 10.0).round() / 10.0);
    all.iter().map(|p| format!("{:>7} {:>7}\n", tenth(p.x), tenth(p.z))).collect()
}
/// Links, rechts und Mitte: quer zum Blick, so liegt das Neue ganz im Bild
fn ends(cx: &Cx) -> [Vec3; 3] {
    let m = viewport::ahead(cx);
    // Je weiter man weg ist, desto länger
    let l = (cx.ed.look.cam.pos.distance(m) * 0.5).clamp(10.0, 300.0);
    let side = cx.ed.look.cam.right().with_y(0.0).normalize_or(Vec3::X) * l;
    [m - side, m + side, m]
}
fn layer(cx: &mut Cx, name: &str, f: impl FnOnce(Vec3, Vec3, Vec3) -> Value) {
    run(cx, &format!("Create a {name}"), |cx| {
        let [a, b, m] = ends(cx);
        let mut v = f(a, b, m);
        v["name"] = free(cx, name).into();
        land(cx, "layer", v)
    });
}
fn spline(cx: &mut Cx, kind: &str) -> Result<ThingId> {
    let [a, b, m] = ends(cx);
    let mut v = json!({ "name": free(cx, kind), "kind": kind, "rows": rows(&[a, m, b]) });
    // Sie sieht aus wie die letzte ihrer Art
    let list = cx.ed.docs.list();
    let p = &cx.ed.docs.p;
    let same = |i: &&skald_edit::Info| beside::land(i) && i.key == "spline" && p.get(i.id, "kind") == Some(json!(kind));
    if let Some(old) = list.iter().rev().find(same) {
        for k in ["width", "paint", "surface", "tile", "bridge"] {
            if let Some(x) = p.get(old.id, k) {
                v[k] = x;
            }
        }
    } else if let Some(g) = list
        .iter()
        .filter(|i| beside::land(i) && i.key == "ground")
        .map(|i| &i.name)
        .find(|n| ["gravel", "earth", "dirt", "path", "road", "sand"].iter().any(|w| n.contains(w)))
    {
        v["paint"] = g.as_str().into();
    }
    land(cx, "spline", v)
}
fn cave(cx: &mut Cx) -> Result<ThingId> {
    let m = viewport::ahead(cx);
    let into = cx.ed.look.cam.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    // Vorn halb im Freien, hinten tief im Berg
    let one = |k: usize| {
        let q = m + into * (k as f32 * 8.0);
        let n = [q.x, m.y + 1.0 - k as f32 * 0.5, q.z, 3.0 + k as f32 * 0.5];
        n.map(|v| format!("{:>7}", short((v * 10.0).round() / 10.0))).join(" ") + "\n"
    };
    let rows: String = (0..4).map(one).collect();
    let name = free(cx, "cave");
    land(cx, "volume", json!({ "name": name, "kind": "cave", "rows": rows }))
}
/// Ein Name, den im Land noch nichts hat
fn free(cx: &mut Cx, base: &str) -> String {
    let list = cx.ed.docs.list();
    let had: HashSet<&str> = list.iter().filter(|i| beside::land(i)).map(|i| i.name.as_str()).collect();
    let more = (2..).map(|n| format!("{base}{n}"));
    std::iter::once(base.to_string()).chain(more).find(|n| !had.contains(n.as_str())).unwrap_or_default()
}
fn land(cx: &mut Cx, key: &str, v: Value) -> Result<ThingId> {
    let files = cx.ed.docs.beside_files("land");
    ensure!(!files.is_empty(), "This scene has no landscape. Write land = \"name\" into it and make lands/name.toml");
    Ok(beside::add(&mut cx.ed.docs.p, &files, key, v)?.thing)
}
/// Auf dieser Länge neben der Straße, wo man gerade hinsieht
fn track(cx: &mut Cx, key: &str, length: f32, mut v: Value) {
    run(cx, &format!("Create a {key}"), |cx| {
        let files = cx.ed.docs.beside_files("track");
        ensure!(!files.is_empty(), "This scene has no race track. Write track = \"name\" and make tracks/name.toml");
        let r = viewport::street(cx).context("The file of the track has an error, repair it first")?;
        ensure!(
            !r.desc.on_land(),
            "This track follows a road of the landscape: give the [[spline]] there a kerb or things along it"
        );
        let near = r.place(viewport::ahead(cx)).context("Look at the road first: it is made where you look")?;
        let from = (viewport::turned(&r, near.s) - length * 0.5).max(0.0).round();
        (v["from"], v["to"]) = (json!(from), json!((from + length).min(r.len.floor())));
        Ok(beside::add(&mut cx.ed.docs.p, &files, key, v)?.thing)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_stand_in_columns() {
        let t = rows(&[Vec3::new(-120.04, 5.0, 3.0), Vec3::new(8.55, 0.0, -1200.0)]);
        assert_eq!(t.lines().next(), Some("   -120       3"));
        assert!(t.lines().nth(1).unwrap().ends_with("  -1200"));
    }
}
