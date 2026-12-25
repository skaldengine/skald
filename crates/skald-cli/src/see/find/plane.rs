//! Zwei Flächen am selben Ort: Der Renderer zeigt mal die eine, mal die andere, es flimmert. Die Höhenkarte zählt nicht
//! mit, sie ist unsichtbar: Zu sehen ist nur das Modell des Geländes.
use super::{Finding, Ground};
use crate::see::{name::label, space::Body};
use glam::Vec3;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Näher beieinander als das entscheidet der Zufall, in Metern
const SAME: f32 = 0.0015;
/// Kleinere gemeinsame Flächen fallen nicht auf, in Quadratmetern
const LEAST: f32 = 0.05;

pub fn z_fighting(g: &Ground) -> Vec<Finding> {
    let found: Vec<(u32, u32, f32, Vec3)> = g.space.bodies.par_iter().flat_map_iter(|b| shared(g, b)).collect();
    // Jedes Paar einmal, die größere der beiden Schätzungen zählt
    let mut pairs = BTreeMap::<(u32, u32), (f32, Vec3)>::new();
    for (a, b, m2, p) in found {
        let e = pairs.entry((a.min(b), a.max(b))).or_insert((0.0, p));
        if m2 > e.0 {
            *e = (m2, p);
        }
    }
    let row = |((a, b), (m2, p)): ((u32, u32), (f32, Vec3))| {
        // Das Gelände selbst rückt niemand weg
        let (a, b) = if land(g, b) { (b, a) } else { (a, b) };
        let (e, other) = (g.w.get(b)?, g.w.get(a).map(|a| label(g.w, a))?);
        let text = format!("{m2:.2} m² of it lie in the same plane as {other}");
        Some(Finding::new("z_fighting", e, m2, LEAST, text).at(p).fix(format!("move it 5 mm away from {other}")))
    };
    pairs.into_iter().filter(|p| p.1.0 > LEAST).filter_map(row).collect()
}
fn land(g: &Ground, id: u32) -> bool {
    g.space.body(id).is_some_and(|i| g.space.bodies[i].land())
}
/// Fläche, die `b` mit Nachbarn teilt: Kennungen, Quadratmeter, eine Stelle
fn shared(g: &Ground, b: &Body) -> Vec<(u32, u32, f32, Vec3)> {
    let mut out = BTreeMap::<u32, (f32, Vec3)>::new();
    let k = Vec3::splat(SAME);
    let near = g.space.near(b.lo - k, b.hi + k);
    for (p, n, m2) in spread(b) {
        for c in near.iter().map(|j| &g.space.bodies[*j]).filter(|c| c.id != b.id) {
            // Nur gleich gerichtete Flächen konkurrieren. Boden auf Deckel sieht niemand.
            let hit = c.ray(p + n * 0.02, -n, 0.02 + SAME).filter(|h| (h.0 - 0.02).abs() < SAME);
            if hit.is_some_and(|h| normal(c.tri(h.1)).dot(n) > 0.9995) {
                let e = out.entry(c.id).or_insert((0.0, p));
                e.0 += m2;
            }
        }
    }
    out.into_iter().map(|(c, (m2, p))| (c, b.id, m2, p)).collect()
}
fn normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    (b - a).cross(c - a).normalize_or(Vec3::Y)
}
/// Stellen nach Fläche verteilt: große Dreiecke bekommen mehrere. Ort, Normale, Quadratmeter je Stelle
fn spread(b: &Body) -> Vec<(Vec3, Vec3, f32)> {
    const MANY: f32 = 400.0;
    let tris: Vec<_> = (0..b.shape.tris.len() as u32).map(|i| b.tri(i)).collect();
    let area = |[a, b, c]: &[Vec3; 3]| (*b - *a).cross(*c - *a).length() * 0.5;
    let each = (tris.iter().map(area).sum::<f32>() / MANY).max(1e-6);
    let (mut out, mut due) = (vec![], 0.5f32);
    for t in &tris {
        due += area(t) / each;
        let n = normal(*t);
        for k in 0..due as u32 {
            // Goldener Schnitt: gleichmäßig verteilt und bei jedem Lauf gleich
            let (u, v) = (((out.len() as f32 + 0.5) * 0.618_034).fract(), ((k as f32 + 0.5) * 0.754_877).fract());
            let (u, v) = if u + v > 1.0 { (1.0 - u, 1.0 - v) } else { (u, v) };
            out.push((t[0] + (t[1] - t[0]) * u + (t[2] - t[0]) * v, n, each));
        }
        due = due.fract();
    }
    out
}
