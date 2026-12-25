//! Der Himmel als Scheibe: Die Sonne wird an ihren Platz gezogen. Rand = Horizont, Mitte = Zenit.
use crate::named::Named;
use crate::{editor::Cx, theme};
use egui::{Align2, Color32, FontId, Pos2, Sense, Stroke, Ui, Vec2, epaint::Mesh, pos2, vec2};
use skald_edit::{Item, json};
use std::f32::consts::{FRAC_PI_4, TAU};

pub fn ui(ui: &mut Ui, cx: &mut Cx, env: Item) {
    let get = |k: &str| cx.ed.docs.p.value(env, k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let col = |k: &str| {
        let v = cx.ed.docs.p.value(env, k).unwrap_or_default();
        [0, 1, 2].map(|i| v[i].as_f64().unwrap_or(0.0).max(0.0) as f32)
    };
    let (angle, height) = (get("sun_angle"), get("sun_height"));
    let side = ui.available_width().min(190.0);
    let (all, resp) = ui.allocate_exact_size(vec2(ui.available_width(), side), Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Sun in the sky").holds(&format!("{angle}° at a height of {height}°"));
    let (mid, r) = (all.center(), side / 2.0 - 13.0);
    sky(ui, mid, r, col("zenith"), col("horizon"));
    let a = angle.to_radians();
    let at = mid + vec2(a.sin(), -a.cos()) * r * (1.0 - height.clamp(0.0, 90.0) / 90.0);
    let c = col("sun_color");
    let k = c.iter().copied().fold(1e-3, f32::max);
    let [cr, cg, cb] = c.map(|v| ((v / k).powf(1.0 / 2.2) * 255.0) as u8);
    let dim = if height < 0.0 { 0.35 } else { 1.0 };
    let sun = Color32::from_rgb(cr, cg, cb);
    let g = ui.painter();
    for (s, a) in [(16.0, 0.10), (11.0, 0.22)] {
        g.circle_filled(at, s, sun.gamma_multiply(a * dim));
    }
    g.circle(at, 6.0, sun.gamma_multiply(dim), Stroke::new(1.5, theme::GAP));
    let text = format!("{angle:.0}°, {height:.0}° high");
    let corner = pos2(all.left() + 2.0, all.bottom() - 6.0);
    g.text(corner, Align2::LEFT_CENTER, text, FontId::proportional(11.0), theme::WEAK);
    if (resp.dragged() || resp.clicked())
        && let Some(q) = resp.interact_pointer_pos()
    {
        let d = q - mid;
        let h = ((1.0 - d.length() / r) * 90.0).clamp(0.5, 90.0);
        let a = if d.length() < 1.0 { angle } else { d.x.atan2(-d.y).to_degrees().rem_euclid(360.0) };
        let near = |v: f32| (v * 2.0).round() / 2.0;
        cx.ed.step(ui.ctx(), "Move the sun", |p| {
            p.set(env, "sun_angle", json!(near(a)))?;
            p.set(env, "sun_height", json!(near(h)))
        });
    }
    resp.on_hover_text("Drag the sun. The rim is the horizon, the centre is straight up");
}
/// Zenit in der Mitte, Horizont am Rand, Kreise bei 30 und 60 Grad
fn sky(ui: &Ui, mid: Pos2, r: f32, top: [f32; 3], low: [f32; 3]) {
    let most = top.iter().chain(&low).copied().fold(1e-3, f32::max);
    let soft = |c: [f32; 3]| {
        let [r, g, b] = c.map(|v| ((v / most).powf(1.0 / 2.2) * 150.0 + 14.0) as u8);
        Color32::from_rgb(r, g, b)
    };
    const N: u32 = 64;
    let mut m = Mesh::default();
    m.colored_vertex(mid, soft(top));
    for i in 0..N {
        m.colored_vertex(mid + Vec2::angled(i as f32 / N as f32 * TAU) * r, soft(low));
        m.add_triangle(0, 1 + i, 1 + (i + 1) % N);
    }
    let g = ui.painter();
    g.add(m);
    let line = Stroke::new(1.0, theme::BRIGHT.gamma_multiply(0.13));
    for h in [30.0, 60.0] {
        g.circle_stroke(mid, r * (1.0 - h / 90.0), line);
    }
    for i in 0..4 {
        let d = Vec2::angled(i as f32 * FRAC_PI_4) * r;
        g.line_segment([mid - d, mid + d], line);
    }
    g.circle_stroke(mid, r, Stroke::new(1.5, theme::EDGE));
    // Blick von oben, −z ist oben
    for (t, x, y) in [("−z", 0.0, -1.0), ("+x", 1.0, 0.0), ("+z", 0.0, 1.0), ("−x", -1.0, 0.0)] {
        let at = mid + vec2(x, y) * (r + 8.0);
        g.text(at, Align2::CENTER_CENTER, t, FontId::proportional(9.5), theme::FAINT);
    }
}
