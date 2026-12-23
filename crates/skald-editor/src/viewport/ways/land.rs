//! Umrisse einer Landschaft: Straßen und Wege, Täler, Flüsse, Höhlen, Pinselstriche und wo etwas gilt.
use super::{Line, Rows, on, trail};
use crate::{
    beside,
    theme::{ACCENT, GOOD, LINK, WARN},
    viewport::dots::{flat, get},
};
use egui::Color32;
use glam::Vec3;
use skald_core::{land::Country, world::World};
use skald_edit::{Info, Value, json};
use skald_land::{SplineDesc, Way};
use std::f32::consts::TAU;

/// So viele Pinselstriche werden gezeigt, die letzten
const STROKES: usize = 400;

pub fn lines(i: &Info, v: &Value, w: &World, out: &mut Vec<Line>) {
    let num = |k: &str| get(v, k).and_then(|n| n.as_f64()).map(|n| n as f32);
    let dim = ACCENT.gamma_multiply(0.5);
    let kind = v["kind"].as_str().unwrap_or_default();
    match i.key.as_str() {
        "" => {
            let h = num("size").unwrap_or(0.0) * 0.5;
            let c = [(-h, -h), (h, -h), (h, h), (-h, h), (-h, -h)].map(|(x, z)| Vec3::new(x, 0.0, z));
            // Viele hundert Meter: Der Rand folgt dem Boden nur grob
            let side = |k: usize| (0..64).map(move |t| c[k].lerp(c[k + 1], t as f32 / 64.0));
            out.push((dim, (0..4).flat_map(side).chain([c[4]]).map(|q| on(w, q)).collect()));
        }
        "spline" => {
            // Wie sie sich ihren Weg gesucht hat, weiß nur das fertige Land
            let found = (v["find"] == true).then(|| w.height.as_ref()?.soil::<Country>()).flatten();
            match found.as_ref().and_then(|c| c.land.line(&i.name)) {
                Some(l) => {
                    edges(&l.way, out);
                    let points = Rows::of(i, v).map(|r| r.points(v["rows"].as_str().unwrap_or_default()));
                    let all: Vec<Vec3> = points.into_iter().flatten().map(|q| Vec3::new(q.x, 0.0, q.z)).collect();
                    out.push((dim, trail(w, &all)));
                }
                None => way(w, v.clone(), out),
            }
        }
        "layer" => match kind {
            "river" => {
                let c = w.height.as_ref().and_then(|h| h.soil::<Country>());
                let run = c.as_ref().and_then(|c| c.land.line(&i.name)).filter(|_| !i.name.is_empty());
                if let Some(l) = run {
                    out.push((LINK, l.way.points().step_by(4).map(|s| s.pos + Vec3::Y * 0.1).collect()));
                }
                let via = get(v, "via").and_then(|a| a.as_array());
                let all = get(v, "from").into_iter().chain(via.into_iter().flatten()).chain(get(v, "to"));
                out.push((dim, trail(w, &all.filter_map(flat).collect::<Vec<_>>())));
            }
            "valley" | "cliff" => {
                let width = v["width"].as_f64().or(v["width"][0].as_f64()).unwrap_or(0.0);
                way(w, json!({"rows": v["rows"], "columns": "x z", "width": width}), out);
            }
            "strokes" => {
                let Some(r) = Rows::of(i, v) else { return };
                let text = v["rows"].as_str().unwrap_or_default();
                for q in r.points(text).iter().rev().take(STROKES) {
                    let low = r.number(text, q.line, "amount").is_some_and(|a| a < 0.0);
                    let wide = r.number(text, q.line, "radius").unwrap_or(1.0);
                    ring(w, Vec3::new(q.x, 0.0, q.z), wide, if low { WARN } else { GOOD }, 28, out);
                }
            }
            _ => {}
        },
        "volume" => {
            let Some(r) = Rows::of(i, v) else { return };
            let text = v["rows"].as_str().unwrap_or_default();
            let all = r.points(text);
            let place = |q: &super::rows::Point| {
                let low = if r.above { w.ground(q.x, q.z) } else { 0.0 };
                Vec3::new(q.x, q.y.unwrap_or(0.0) + low, q.z)
            };
            out.push((ACCENT, all.iter().map(place).collect()));
            let tall = num("tall").unwrap_or(1.0);
            for q in all.iter().take(60) {
                let (m, r) = (place(q), r.number(text, q.line, "radius").unwrap_or(1.0));
                let (x, y, z) = (Vec3::X * r, Vec3::Y * r * tall, Vec3::Z * r);
                [(x, z), (x, y), (z, y)].iter().for_each(|(a, b)| out.push((LINK, circle(m, *a, *b, 40))));
            }
        }
        _ => {}
    }
    for (at, radius, area, c) in [("at", "radius", "area", ACCENT), ("where.at", "where.radius", "where.area", LINK)] {
        if let (Some(m), Some(r)) = (get(v, at).and_then(flat), num(radius).filter(|r| *r > 0.0)) {
            ring(w, m, r, c, 160, out);
        }
        let all = get(v, area).and_then(|a| a.as_array()).into_iter().flatten();
        let mut all: Vec<Vec3> = all.filter_map(flat).collect();
        all.extend((all.len() > 2).then(|| all[0]));
        if all.len() > 1 {
            out.push((c, trail(w, &all)));
        }
    }
}
/// Mitte und Ränder einer Linie, wie sie die Engine zieht
fn way(w: &World, v: Value, out: &mut Vec<Line>) {
    let Ok(d) = serde_json::from_value::<SplineDesc>(v) else { return };
    if let Ok(l) = Way::new(&d, |x, z| w.ground(x, z)) {
        edges(&l, out);
    }
}
fn edges(l: &Way, out: &mut Vec<Line>) {
    let run = |side: f32| -> Vec<Vec3> {
        let all = l.points().step_by(4).chain([l.at(l.length())]);
        all.map(|s| s.pos + s.right * s.width * side + Vec3::Y * 0.1).collect()
    };
    let wide = l.widest() > 0.0;
    out.push((if wide { ACCENT.gamma_multiply(0.45) } else { ACCENT }, run(0.0)));
    if wide {
        [-0.5, 0.5].iter().for_each(|s| out.push((ACCENT, run(*s))));
    }
}
fn circle(m: Vec3, u: Vec3, v: Vec3, n: usize) -> Vec<Vec3> {
    let at = |i: usize| (i as f32 / n as f32 * TAU).sin_cos();
    (0..=n).map(at).map(|(s, c)| m + u * c + v * s).collect()
}
fn ring(w: &World, m: Vec3, r: f32, c: Color32, n: usize, out: &mut Vec<Line>) {
    let flat = circle(m, Vec3::X * r, Vec3::Z * r, n);
    out.push((c, flat.into_iter().map(|q| on(w, q)).collect()));
}
/// Wo ihr Zeichen im Bild steht, `None`: Sie gilt überall
pub fn middle(w: &World, i: &Info, v: &Value) -> Option<Vec3> {
    if let Some(r) = Rows::of(i, v) {
        let all = r.points(v[r.key].as_str()?);
        let q = all.get(if beside::track(i) { 0 } else { all.len() / 2 })?;
        let g = w.ground(q.x, q.z);
        return Some(Vec3::new(q.x, q.y.map_or(g, |y| if r.above { g + y } else { y }), q.z));
    }
    if !beside::land(i) {
        return None;
    }
    let mean = |k: &str| {
        let all: Vec<Vec3> = get(v, k)?.as_array()?.iter().filter_map(flat).collect();
        (!all.is_empty()).then(|| all.iter().sum::<Vec3>() / all.len() as f32)
    };
    let one = |k: &str| get(v, k).and_then(flat);
    let at = one("at").or_else(|| one("from")).or_else(|| mean("area"));
    let at = at.or_else(|| one("where.at")).or_else(|| mean("where.area"))?;
    Some(at.with_y(w.ground(at.x, at.z)))
}
