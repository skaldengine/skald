use super::{new, run};
use crate::{action::Action, beside, editor::Cx, theme::icons, viewport, viewport::short};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_edit::{ThingId, Value, json};
use std::collections::HashSet;

const LAND: &str = "Create/Landscape";
const TRACK: &str = "Create/Race track";

pub const ACTIONS: &[Action] = &[
    new("make.road", "Road", LAND, icons::ROAD_HORIZON, |cx| piece(cx, "road")),
    new("make.path", "Path", LAND, icons::PATH, |cx| piece(cx, "path")),
    new("make.stream", "River with its own valley", LAND, icons::WAVES, |cx| piece(cx, "river")),
    new("make.lake", "Lake", LAND, icons::SWIMMING_POOL, |cx| piece(cx, "lake")),
    new("make.peak", "Mountain", LAND, icons::MOUNTAINS, |cx| piece(cx, "peak")),
    new("make.plateau", "Even ground, for a village or a clearing", LAND, icons::STACK_SIMPLE, |cx| {
        piece(cx, "plateau")
    }),
    new("make.valley", "Valley", LAND, icons::WAVE_SAWTOOTH, |cx| piece(cx, "valley")),
    new("make.cliff", "Cliff", LAND, icons::STAIRS, |cx| piece(cx, "cliff")),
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

fn xz(p: Vec3) -> Value {
    let r = |v: f32| (v as f64 * 10.0).round() / 10.0;
    json!([r(p.x), r(p.z)])
}
fn ends(cx: &Cx) -> [Vec3; 3] {
    let m = viewport::ahead(cx);
    let l = (cx.ed.look.cam.pos.distance(m) * 0.5).clamp(10.0, 300.0);
    let side = cx.ed.look.cam.right().with_y(0.0).normalize_or(Vec3::X) * l;
    [m - side, m + side, m]
}
fn piece(cx: &mut Cx, kind: &str) {
    run(cx, &format!("Create a {kind}"), |cx| {
        let [a, b, m] = ends(cx).map(|p| [p.x, p.z].map(|v| (f64::from(v) * 10.0).round() / 10.0));
        let points = match kind {
            "lake" | "peak" | "plateau" => vec![m],
            "river" => vec![a, b],
            _ => vec![a, m, b],
        };
        let files = land_files(cx)?;
        Ok(cx.ed.docs.p.add_to_land(&files, kind, &points, None, &Default::default())?.0)
    });
}
fn land_files(cx: &Cx) -> Result<Vec<String>> {
    let files = cx.ed.docs.beside_files("land");
    ensure!(!files.is_empty(), "This scene has no landscape. Write land = \"name\" into it and make lands/name.toml");
    Ok(files)
}
fn cave(cx: &mut Cx) -> Result<ThingId> {
    let m = viewport::ahead(cx);
    let into = cx.ed.look.cam.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let one = |k: usize| {
        let q = m + into * (k as f32 * 8.0);
        let n = [q.x, m.y + 1.0 - k as f32 * 0.5, q.z, 3.0 + k as f32 * 0.5];
        n.map(|v| format!("{:>7}", short((v * 10.0).round() / 10.0))).join(" ") + "\n"
    };
    let rows: String = (0..4).map(one).collect();
    let name = free(cx, "cave");
    land(cx, "volume", json!({ "name": name, "kind": "cave", "rows": rows }))
}
fn free(cx: &mut Cx, base: &str) -> String {
    let list = cx.ed.docs.list();
    let had: HashSet<&str> = list.iter().filter(|i| beside::land(i)).map(|i| i.name.as_str()).collect();
    let more = (2..).map(|n| format!("{base}{n}"));
    std::iter::once(base.to_string()).chain(more).find(|n| !had.contains(n.as_str())).unwrap_or_default()
}
fn land(cx: &mut Cx, key: &str, v: Value) -> Result<ThingId> {
    let files = land_files(cx)?;
    Ok(beside::add(&mut cx.ed.docs.p, &files, key, v)?.thing)
}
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
