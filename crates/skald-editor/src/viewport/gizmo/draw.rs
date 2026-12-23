//! Griffe zeichnen: farbige Achsen, der gegriffene in Laternengelb, alles mit feinem dunklem Rand.
use super::{Frame, Handle, SIZE, hit};
use crate::{
    theme::{self, ACCENT, AXES},
    viewport::{Proj, Tool},
};
use egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke, epaint::PathShape};

pub fn all(g: &Painter, p: &Proj, f: &Frame, over: Option<Handle>, held: Option<Handle>) {
    let Some(mid) = p.at(f.at) else { return };
    match f.tool {
        Tool::Select | Tool::Measure | Tool::Brush | Tool::Block | Tool::Land | Tool::Tiles => {}
        Tool::Move => moving(g, p, f, mid, over, held),
        Tool::Rotate => turning(g, p, f, mid, over),
        Tool::Scale => scaling(g, p, f, mid, over),
    }
}
/// Beim Ziehen tritt alles andere zurück
fn tint(h: Handle, base: Color32, over: Option<Handle>) -> Color32 {
    if over == Some(h) { ACCENT } else { base }
}
fn moving(g: &Painter, p: &Proj, f: &Frame, mid: Pos2, over: Option<Handle>, held: Option<Handle>) {
    let show = |h: Handle| held.is_none() || held == Some(h);
    for i in (0..3).filter(|i| hit::shown(p, f, *i) && show(Handle::Plane(*i))) {
        let c = tint(Handle::Plane(i), AXES[i], over);
        let q: Vec<Pos2> = hit::corners(f, i).iter().filter_map(|c| p.at(*c)).collect();
        let fill = c.gamma_multiply(if over == Some(Handle::Plane(i)) { 0.55 } else { 0.22 });
        g.add(PathShape::convex_polygon(q, fill, Stroke::new(1.3, c)));
    }
    for i in far_first(p, f) {
        let h = Handle::Move(i);
        if !show(h) || f.faces(p, i) {
            continue;
        }
        let (Some(a), Some(b)) = (p.at(f.at + f.axis(i) * f.size * 0.13), p.at(f.at + f.axis(i) * f.size)) else {
            continue;
        };
        let c = tint(h, AXES[i], over);
        line(g, a, b, c);
        cone(g, a, b, c);
    }
    if show(Handle::Surface) {
        dot(g, mid, 5.5, tint(Handle::Surface, theme::BRIGHT, over));
    }
}
fn scaling(g: &Painter, p: &Proj, f: &Frame, mid: Pos2, over: Option<Handle>) {
    if !f.can.scale {
        return;
    }
    for i in far_first(p, f) {
        let Some(b) = p.at(f.at + f.axis(i) * f.size).filter(|_| !f.faces(p, i)) else { continue };
        let c = tint(Handle::Scale(i), AXES[i], over);
        line(g, mid, b, c);
        let r = egui::Rect::from_center_size(b, egui::vec2(10.0, 10.0));
        g.rect_filled(r.expand(1.2), 2.5, theme::shade(150));
        g.rect_filled(r, 2.0, c);
    }
    let r = egui::Rect::from_center_size(mid, egui::vec2(12.0, 12.0));
    g.rect_filled(r.expand(1.2), 2.5, theme::shade(150));
    g.rect_filled(r, 2.0, tint(Handle::Grow, theme::BRIGHT, over));
}
fn turning(g: &Painter, p: &Proj, f: &Frame, mid: Pos2, over: Option<Handle>) {
    if !f.can.turn {
        return;
    }
    g.circle_filled(mid, SIZE, theme::shade(26));
    let c = tint(Handle::Roll, theme::BRIGHT.gamma_multiply(0.55), over);
    g.circle_stroke(mid, SIZE * 1.18, Stroke::new(3.4, theme::shade(70)));
    g.circle_stroke(mid, SIZE * 1.18, Stroke::new(1.6, c));
    for (i, axis) in f.turns().map(|i| (i, AXES[i])) {
        let c = tint(Handle::Turn(i), axis, over);
        let pts = hit::arc(p, f, i);
        let w = if over == Some(Handle::Turn(i)) { 3.4 } else { 2.4 };
        g.add(Shape::line(pts.clone(), Stroke::new(w + 2.2, theme::shade(90))));
        g.add(Shape::line(pts, Stroke::new(w, c)));
    }
    dot(g, mid, 3.0, theme::BRIGHT);
}
/// Was näher am Auge liegt, kommt zuletzt
fn far_first(p: &Proj, f: &Frame) -> [usize; 3] {
    let mut o = [0, 1, 2];
    let depth = |i: &usize| f.axis(*i).dot(p.cam.forward());
    o.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
    o
}
fn line(g: &Painter, a: Pos2, b: Pos2, c: Color32) {
    g.line_segment([a, b], Stroke::new(4.6, theme::shade(90)));
    g.line_segment([a, b], Stroke::new(2.6, c));
}
fn dot(g: &Painter, at: Pos2, r: f32, c: Color32) {
    g.circle_filled(at, r + 1.4, theme::shade(150));
    g.circle_filled(at, r, c);
}
/// Pfeilspitze, auf einer Seite dunkler, damit sie rund wirkt
fn cone(g: &Painter, a: Pos2, b: Pos2, c: Color32) {
    let d = (b - a).normalized();
    let (tip, side) = (b + d * 7.0, d.rot90() * 5.6);
    let base = b - d * 9.0;
    let edge = Stroke::new(1.6, theme::shade(120));
    g.add(PathShape::convex_polygon(vec![tip, base + side, base - side], c, edge));
    let dark = Color32::from_rgb((c.r() as f32 * 0.68) as u8, (c.g() as f32 * 0.68) as u8, (c.b() as f32 * 0.68) as u8);
    let mut m = Mesh::default();
    m.colored_vertex(tip, dark);
    m.colored_vertex(base, dark);
    m.colored_vertex(base + if side.y > 0.0 { side } else { -side }, dark);
    m.add_triangle(0, 1, 2);
    g.add(m);
}
