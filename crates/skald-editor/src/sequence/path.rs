//! Der Weg der Kamera im Bild: Linie, Schlüssel, und wo sie gerade steht.
use super::{cut::Pick, eval};
use crate::{
    editor::Cx,
    theme,
    viewport::{Cam, Proj},
};
use egui::{Painter, Stroke};
use glam::Vec3;

/// So fein ist die Linie durch eine Einstellung
const STEPS: usize = 48;

pub fn draw(g: &Painter, cx: &mut Cx, p: &Proj) {
    if !cx.ed.sequence.open() || cx.ed.look.film.is_some() {
        return;
    }
    let c = cx.ed.cut();
    let (time, pick) = (cx.ed.sequence.time, cx.ed.sequence.pick);
    let Some(l) = &cx.live else { return };
    let w = l.game.world.borrow();
    let now = c.at(time);
    for (i, s) in c.shots.iter().enumerate() {
        let on = now == Some(i);
        let ink = if on { theme::ACCENT } else { theme::ACCENT_DIM.gamma_multiply(0.6) };
        let line = eval::path(s, &w, STEPS);
        for k in line.windows(2) {
            if let Some(q) = p.line(k[0].0, k[1].0) {
                g.line_segment(q, Stroke::new(if on { 2.0 } else { 1.2 }, ink));
            }
        }
        if !on {
            continue;
        }
        for (nr, k) in s.list("key").iter().enumerate() {
            let Some(at) = eval::vec(k, "pos") else { continue };
            let Some(q) = p.at(at) else { continue };
            let chosen = pick == Some(Pick { thing: s.id, list: "key", nr });
            if let Some(look) = eval::vec(k, "look")
                && let Some(b) = p.line(at, at + (look - at).normalize_or_zero() * 0.8)
            {
                g.line_segment(b, Stroke::new(1.0, ink.gamma_multiply(0.7)));
            }
            g.circle(
                q,
                if chosen { 6.0 } else { 4.0 },
                if chosen { theme::BRIGHT } else { ink },
                Stroke::new(1.0, theme::WELL),
            );
        }
    }
    if let Some(f) = eval::film(&c, &w, time, w.scene.camera.fov) {
        body(g, p, &f.cam);
    }
}
/// Kamera als Pyramide
fn body(g: &Painter, p: &Proj, c: &Cam) {
    let far = (p.metre(c.pos) * 60.0).clamp(0.15, 3.0);
    let h = far * (c.fov.to_radians() * 0.5).tan();
    let (r, u, mid) = (c.right() * h * 16.0 / 9.0, c.up() * h, c.pos + c.forward() * far);
    let q = [mid - r - u, mid + r - u, mid + r + u, mid - r + u];
    let ink = Stroke::new(1.5, theme::BRIGHT);
    let line = |a: Vec3, b: Vec3| {
        if let Some(l) = p.line(a, b) {
            g.line_segment(l, ink);
        }
    };
    for i in 0..4 {
        line(q[i], q[(i + 1) % 4]);
        line(c.pos, q[i]);
    }
    line(mid + u * 1.15 - r * 0.25, mid + u * 1.5);
    line(mid + u * 1.15 + r * 0.25, mid + u * 1.5);
}
