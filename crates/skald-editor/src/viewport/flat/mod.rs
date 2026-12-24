//! 2D-Szenen im Bildbereich: gerade von vorn, mit Rahmen um die Auswahl und einem Raster über dem Bild.
pub mod grips;
mod solid;

use super::{Cam, Proj, shapes::Wire};
use crate::{editor::Cx, theme};
use egui::Stroke;
use glam::{Vec2, Vec3};
use skald_core::world::{Entity, World};

/// Blick von vorn, der so viel zeigt wie die Kamera des Spiels
pub fn start(w: &World) -> Cam {
    let c = &w.cam;
    let half = (c.fov.to_radians() * 0.5).tan() * c.pos.distance(c.target);
    let fov = 40.0f32;
    let dist = half / (fov.to_radians() * 0.5).tan();
    Cam { pos: c.target.with_z(dist), yaw: 0.0, pitch: 0.0, fov, dist }
}
pub fn on(cx: &Cx) -> bool {
    cx.live.as_ref().is_some_and(|l| l.game.world.borrow().is_flat())
}
/// Ecken dessen, was man von einem Ding sieht, sonst seines Körpers
pub fn corners(w: &World, e: &Entity) -> Option<[Vec2; 4]> {
    let body = || e.box2().map(|(a, b)| [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)]);
    w.corners2(e).or_else(body)
}
/// Rahmen um ein Bild und die Reichweite seiner Lampe
pub fn frame(line: &Wire, w: &World, e: &Entity) {
    if let Some(c) = w.corners2(e) {
        line.path(c.into_iter().chain([c[0]]).map(|p| p.extend(0.0)));
    }
}
pub fn body(line: &Wire, e: &Entity) {
    if let Some((a, b)) = e.box2() {
        line.path([a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y), a].map(|p| p.extend(0.0)));
    }
}
/// Ort in der Bildebene unter einem Bildpunkt
fn plane(p: &Proj, q: egui::Pos2) -> Vec2 {
    let (o, d) = p.ray(q);
    (o - d * (o.z / d.z)).truncate()
}
/// Linke untere und rechte obere Ecke dessen, was zu sehen ist
fn seen(p: &Proj) -> (Vec2, Vec2) {
    (plane(p, p.rect.left_bottom()), plane(p, p.rect.right_top()))
}
/// Alles, woran man stößt oder worauf man steht
pub fn firm(g: &egui::Painter, cx: &Cx) {
    let p = cx.ed.look.world();
    let (lo, hi) = seen(&p);
    if let Some(l) = &cx.live {
        solid::draw(g, &p, &l.game.world.borrow(), lo, hi);
    }
}
/// Jeder Meter eine feine, alle zehn eine kräftige Linie. Was zu eng würde, fällt weg
pub fn grid(g: &egui::Painter, p: &Proj) {
    let per = 1.0 / p.metre(Vec3::ZERO);
    let (lo, hi) = seen(p);
    for (step, strong) in [(1.0, 0.10), (10.0, 0.22)] {
        if per * step < 9.0 {
            continue;
        }
        let color = theme::BRIGHT.gamma_multiply(strong);
        let w = Wire { g, p, stroke: Stroke::new(1.0, color) };
        for x in (lo.x / step).ceil() as i32..=(hi.x / step).floor() as i32 {
            let x = x as f32 * step;
            w.line(Vec3::new(x, lo.y, 0.0), Vec3::new(x, hi.y, 0.0));
        }
        for y in (lo.y / step).ceil() as i32..=(hi.y / step).floor() as i32 {
            let y = y as f32 * step;
            w.line(Vec3::new(lo.x, y, 0.0), Vec3::new(hi.x, y, 0.0));
        }
    }
}
