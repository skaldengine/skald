//! Was in einer 2D-Szene fest ist, so wie es die Physik kennt: Kacheln, Schrägen, Böden, die nur von oben tragen, und
//! die Körper der Dinge.
use crate::{theme, viewport::Proj};
use egui::{Painter, Pos2, Shape, Stroke, pos2, vec2};
use glam::Vec2;
use skald_core::{scene::flat2d::solid::Solid, world::World};

/// Mehr Flächen auf einmal liest niemand
const MOST: usize = 4000;

/// `lo`, `hi`: was gerade zu sehen ist
pub fn draw(g: &Painter, p: &Proj, w: &World, lo: Vec2, hi: Vec2) {
    let Some(f) = &w.flat else { return };
    for s in f.stage.solids.near(lo, hi).iter().take(MOST) {
        one(g, p, s);
    }
    // Körper bewegen sich, sie stehen nicht im Raster
    for (a, b) in w.entities.iter().filter_map(|e| e.box2()).filter(|(a, b)| b.cmpge(lo).all() && a.cmple(hi).all()) {
        let ring = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
        let ring: Option<Vec<Pos2>> = ring.iter().map(|v| p.at(v.extend(0.0))).collect();
        g.extend(ring.map(|r| Shape::closed_line(r, Stroke::new(1.3, theme::LINK))));
    }
}
fn one(g: &Painter, p: &Proj, s: &Solid) {
    let ring: Option<Vec<Pos2>> = s.corners().iter().map(|v| p.at(v.extend(0.0))).collect();
    let Some(ring) = ring else { return };
    let ink = theme::GOOD;
    if !s.one_way {
        g.add(Shape::convex_polygon(ring, ink.gamma_multiply(0.22), Stroke::new(1.0, ink.gamma_multiply(0.8))));
        return;
    }
    // Von unten geht man hindurch: nur die Oberkante ist kräftig, Pfeile zeigen den Weg
    g.add(Shape::convex_polygon(ring, ink.gamma_multiply(0.08), Stroke::NONE));
    let top = |x: f32| p.at(Vec2::new(x, s.top(x)).extend(0.0));
    let (Some(a), Some(b)) = (top(s.min.x), top(s.max.x)) else { return };
    let mid = (s.min.x + s.max.x) * 0.5;
    match (s.is_cell(), top(mid)) {
        (true, Some(m)) => g.add(Shape::line(vec![a, m, b], Stroke::new(2.2, ink))),
        _ => g.line_segment([a, b], Stroke::new(2.2, ink)),
    };
    let n = ((b.x - a.x) / 36.0).ceil().clamp(1.0, 60.0);
    for i in 0..n as i32 {
        let q = a.lerp(b, (i as f32 + 0.5) / n) + vec2(0.0, 11.0);
        g.line_segment([q, pos2(q.x, q.y - 7.0)], Stroke::new(1.2, ink));
        g.add(Shape::line(vec![q + vec2(-3.0, -4.0), q - vec2(0.0, 7.0), q + vec2(3.0, -4.0)], Stroke::new(1.2, ink)));
    }
}
