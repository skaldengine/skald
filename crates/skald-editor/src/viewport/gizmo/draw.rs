//! Griffe zeichnen: farbige Achsen, der gegriffene in Laternengelb, alles mit feinem dunklem Rand.
use super::{Frame, Handle, SIZE, hit, sheet};
use crate::{
    theme::{self, ACCENT, AXES},
    viewport::{Proj, Tool},
};
use egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke, epaint::PathShape};

pub fn all(g: &Painter, p: &Proj, f: &Frame, over: Option<Handle>, held: Option<Handle>) {
    if f.tool == Tool::Rect {
        return rectangle(g, p, f, over);
    }
    let Some(mid) = p.at(f.at) else { return };
    match f.tool {
        Tool::Move => moving(g, p, f, mid, over, held),
        Tool::Rotate => turning(g, p, f, mid, over),
        Tool::Scale => scaling(g, p, f, mid, over),
        Tool::All => everything(g, p, f, mid, over, held),
        _ => {}
    }
}
fn everything(g: &Painter, p: &Proj, f: &Frame, mid: Pos2, over: Option<Handle>, held: Option<Handle>) {
    if held.is_none() || matches!(held, Some(Handle::Turn(_))) {
        rings(g, p, &hit::inner(f), over);
    }
    moving(g, p, f, mid, over, held);
    if !f.can.scale || !matches!(held, None | Some(Handle::Scale(_) | Handle::Grow)) {
        return;
    }
    for i in (0..3).filter(|i| f.own && !f.faces(p, *i)) {
        if let Some(b) = p.at(f.at + f.axis(i) * f.size * hit::BOX) {
            square(g, b, 10.0, tint(Handle::Scale(i), AXES[i], over));
        }
    }
    square(g, mid, 12.0, tint(Handle::Grow, theme::BRIGHT, over));
}
fn rectangle(g: &Painter, p: &Proj, f: &Frame, over: Option<Handle>) {
    let Some(s) = f.sheet else { return };
    let all = sheet::points(p, f, &s);
    let Some(corners) = all[..4].iter().copied().collect::<Option<Vec<Pos2>>>() else { return };
    let fill = if over == Some(Handle::Plane(s.normal)) { ACCENT.gamma_multiply(0.12) } else { Color32::TRANSPARENT };
    g.add(PathShape::convex_polygon(corners.clone(), fill, Stroke::new(3.4, theme::shade(90))));
    for i in 0..4 {
        let c = tint(Handle::Edge(sheet::EDGES[4 + i]), theme::LINK, over);
        g.line_segment([corners[i], corners[(i + 1) % 4]], Stroke::new(1.6, c));
    }
    for (edge, at) in sheet::EDGES.into_iter().zip(all).filter(|_| f.can.scale) {
        if let Some(at) = at {
            dot(g, at, if edge.contains(&0) { 3.0 } else { 4.6 }, tint(Handle::Edge(edge), theme::BRIGHT, over));
        }
    }
}
fn square(g: &Painter, at: Pos2, size: f32, c: Color32) {
    let r = egui::Rect::from_center_size(at, egui::Vec2::splat(size));
    g.rect_filled(r.expand(1.2), 2.5, theme::shade(150));
    g.rect_filled(r, 2.0, c);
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
    if f.tool == Tool::Move && show(Handle::Surface) {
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
        square(g, b, 10.0, c);
    }
    square(g, mid, 12.0, tint(Handle::Grow, theme::BRIGHT, over));
}
fn turning(g: &Painter, p: &Proj, f: &Frame, mid: Pos2, over: Option<Handle>) {
    if !f.can.turn {
        return;
    }
    g.circle_filled(mid, SIZE, theme::shade(26));
    let c = tint(Handle::Roll, theme::BRIGHT.gamma_multiply(0.55), over);
    g.circle_stroke(mid, SIZE * 1.18, Stroke::new(3.4, theme::shade(70)));
    g.circle_stroke(mid, SIZE * 1.18, Stroke::new(1.6, c));
    rings(g, p, f, over);
    dot(g, mid, 3.0, theme::BRIGHT);
}
fn rings(g: &Painter, p: &Proj, f: &Frame, over: Option<Handle>) {
    if !f.can.turn {
        return;
    }
    for (i, axis) in f.turns().map(|i| (i, AXES[i])) {
        let c = tint(Handle::Turn(i), axis, over);
        let pts = hit::arc(p, f, i);
        let w = if over == Some(Handle::Turn(i)) { 3.4 } else { 2.4 };
        g.add(Shape::line(pts.clone(), Stroke::new(w + 2.2, theme::shade(90))));
        g.add(Shape::line(pts, Stroke::new(w, c)));
    }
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
