//! Umriss einer Rennstrecke: Ränder, Startlinie, Plätze der Aufstellung, Kerbs, Wände und Streifen.
use super::Line;
use crate::{
    docs::Docs,
    theme::{ACCENT, GOOD, LINK, WARN},
    viewport::dots::turned,
};
use egui::Color32;
use glam::Vec3;
use serde::de::DeserializeOwned;
use skald_core::{assets::Assets, world::World};
use skald_drive::track::{
    Road, TrackDesc,
    desc::{KerbDesc, PatchDesc, Side, WallDesc},
};
use skald_edit::{Info, Value};

/// So groß ist ein Platz der Aufstellung
const CAR: [f32; 2] = [4.6, 1.9];

/// Straße, wie sie im Text steht, `None`: Dort ist gerade ein Fehler
pub fn road(docs: &Docs, a: &Assets, w: &World) -> Option<Road> {
    let d = TrackDesc::parse(&docs.p.text(&docs.beside("track")?)?).ok()?;
    if d.on_land() {
        // Ihr Verlauf steht im Land, die Welt hat ihn schon ausgerechnet
        return Some(w.garage.as_ref()?.track.as_ref()?.road.clone());
    }
    let h = w.height.as_ref();
    Road::new(&d, &a.surfaces_of_cars().ok()?, &|x, z| h.map_or(0.0, |h| h.at(x, z))).ok()
}
pub fn lines(i: &Info, v: &Value, r: &Road, out: &mut Vec<Line>) {
    let main = i.key.is_empty();
    let edge = if main { ACCENT } else { ACCENT.gamma_multiply(0.35) };
    for side in [-1.0, 1.0] {
        out.push((edge, run(r, 0.0, r.len, &|half| side * half)));
    }
    if main || i.key == "grid" {
        let half = r.at(r.wrap(r.start)).half;
        out.push((GOOD, vec![at(r, r.start, -half), at(r, r.start, half)]));
        for k in 0..r.desc.grid.slots.min(80) {
            let (s, t) = r.slot(k);
            let (l, b) = (CAR[0], CAR[1] * 0.5);
            let corners = [(0.0, -b), (0.0, b), (l, b), (l, -b), (0.0, -b)];
            out.push((GOOD, corners.map(|(back, side)| at(r, s - back, t + side)).to_vec()));
        }
    }
    match i.key.as_str() {
        "lines" => out.push((WARN, run(r, 0.0, r.len, &|_| 0.0))),
        "kerb" => {
            let Some(d) = read::<KerbDesc>(v) else { return };
            for k in r.kerbs.iter().filter(|k| k.desc == d) {
                band(r, k.from, k.to, k.side, [0.0, d.width], WARN, out);
            }
        }
        "wall" => {
            let Some(d) = read::<WallDesc>(v) else { return };
            stretch(r, [d.from, d.to], d.side, |a, b, side| band(r, a, b, side, [d.gap, d.gap], LINK, out));
        }
        "patch" => {
            let Some(d) = read::<PatchDesc>(v) else { return };
            stretch(r, [d.from, d.to], d.side, |a, b, side| band(r, a, b, side, [d.gap, d.gap + d.width], GOOD, out));
        }
        _ => {}
    }
}
fn read<T: DeserializeOwned>(v: &Value) -> Option<T> {
    serde_json::from_value(v.clone()).ok()
}
/// Meter der Datei in Meter der Straße, für jede gemeinte Seite einmal
fn stretch(r: &Road, [from, to]: [f32; 2], side: Side, mut f: impl FnMut(f32, f32, usize)) {
    let (a, b) = (turned(r, from), turned(r, to));
    for k in 0..2 {
        if side.has(if r.desc.reverse { 1 - k } else { k }) {
            f(a.min(b), a.max(b), k);
        }
    }
}
/// Ein Streifen neben der Straße, `side` 0 links und 1 rechts
fn band(r: &Road, from: f32, to: f32, side: usize, wide: [f32; 2], c: Color32, out: &mut Vec<Line>) {
    let s = if side == 0 { -1.0 } else { 1.0 };
    let mut both = wide.map(|w| run(r, from, to, &|half| s * (half + w)));
    if wide[0] == wide[1] {
        both[1].clear();
    }
    both[1].reverse();
    let [mut line, back] = both;
    line.extend(back);
    if wide[0] != wide[1] {
        line.extend(line.first().copied());
    }
    out.push((c, line));
}
/// Der Straße entlang, `t`: Meter quer aus der halben Breite
fn run(r: &Road, from: f32, to: f32, t: &dyn Fn(f32) -> f32) -> Vec<Vec3> {
    let n = ((to - from) / 2.0).ceil().clamp(1.0, 8000.0) as usize;
    let s = |i: usize| from + (to - from) * i as f32 / n as f32;
    (0..=n).map(|i| at(r, s(i), t(r.at(r.wrap(s(i))).half))).collect()
}
fn at(r: &Road, s: f32, t: f32) -> Vec3 {
    r.pose(s, t).0 + Vec3::Y * 0.08
}
