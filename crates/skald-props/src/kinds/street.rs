//! Licht und Zeichen: Laterne, Laternenpfahl, Feuerstelle, Steinmal, Sockel.
use super::masonry::courses;
use crate::{
    cut::Cut,
    form::arc,
    kit::{Kit, Solid, times},
};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Handlaterne aus Eisen und Glas mit brennender Kerze. Oben ein Bügel
pub fn lantern(k: &mut Kit) {
    let (w, tall) = (k.size.x * 0.5, k.size.y);
    let (body, c) = (tall * 0.70, k.iron().cell(k.cell.min(0.02)));
    lamp(k, w, body, c);
    k.rod("iron", &arc(V(0.0, body + 0.01, 0.0), w * 0.62, 0.0, 180.0, 0.0035, 20), c);
    k.rod("iron", &arc(V(0.0, tall - w * 0.12, 0.0), w * 0.12, 90.0, 450.0, 0.003, 16), c);
    k.solid_box(V(0.0, body * 0.5, 0.0), V(w, body * 0.5, w));
    glow(k, V(0.0, body * 0.42, 0.0), 3.0);
}
/// Licht der Flamme
fn glow(k: &mut Kit, at: Vec3, power: f32) {
    let p = k.at.transform_point3(at);
    let pos = format!("[{:.3}, {:.3}, {:.3}]", p.x, p.y, p.z);
    // Was leuchtet, tut es nur so stark, wie sein Ding es will
    k.key("glow = 1");
    k.key(&format!(
        "light = {{ pos = {pos}, kelvin = 1950, power = {power:.1}, radius = 0.02, gap = 0.04, curve = \"candle\" }}"
    ));
}
/// Gehäuse einer Laterne mit Kerze: halbe Breite, Höhe
fn lamp(k: &mut Kit, w: f32, tall: f32, c: Cut) {
    let (foot, eave) = (tall * 0.07, tall * 0.76);
    let (y, half) = ((foot + eave) * 0.5, (eave - foot) * 0.5);
    k.bar("iron", V(0.0, foot * 0.5, 0.0), V(w, foot * 0.5, w), c);
    for i in 0..4 {
        k.turned(i as f32 * 90.0, |k| {
            k.bar("iron", V(w * 0.86, y, w * 0.86), V(w * 0.07, half, w * 0.07), c);
            k.pane("pane", V(0.0, y, w * 0.86), w * 0.80, half);
            k.bar("iron", V(0.0, y, w * 0.875), V(w * 0.80, w * 0.03, w * 0.03), c);
            k.bar("iron", V(0.0, eave, w * 0.86), V(w * 0.93, w * 0.06, w * 0.07), c);
        });
    }
    // Vierseitiges Dach, darüber der Kamin
    let high = tall * 0.92 - eave;
    let roof = Affine3A::from_translation(V(0.0, eave + high * 0.5, 0.0));
    k.body("iron", V(w * 1.1, high * 0.5, w * 1.1), c, roof, |p| {
        let s = 1.0 - 0.72 * (p.y / high + 0.5).clamp(0.0, 1.0).powf(0.8);
        V(p.x * s, p.y, p.z * s)
    });
    let top = [(0.0, 0.9), (0.22, 0.9), (0.22, 0.96), (0.32, 0.97), (0.0, 1.0)];
    k.spin("iron", &top.map(|(r, y)| (r * w, y * tall)), c);
    let wax = c.rough(0.001).cell(0.01);
    let candle = [(0.0, 0.07), (0.24, 0.07), (0.23, 0.32), (0.16, 0.33), (0.0, 0.315)];
    k.spin("wax", &candle.map(|(r, y)| (r * w, y * tall)), wax);
    let flame = [(0.0, 0.33), (0.05, 0.35), (0.09, 0.39), (0.04, 0.45), (0.0, 0.50)];
    k.spin("flame", &flame.map(|(r, y)| (r * w, y * tall)), wax.rough(0.0));
}
/// Pfahl mit Ausleger, daran hängt eine Laterne
pub fn lamp_post(k: &mut Kit) {
    let (tall, c, out) = (k.size.y, k.wood(), k.size.x * 0.62);
    let x = -k.size.x * 0.5 + 0.07;
    k.bar("timber", V(x, tall * 0.5 - 0.2, 0.0), V(0.06, tall * 0.5 + 0.2, 0.06), c.round(0.012));
    k.beam("timber", V(x - 0.03, tall - 0.16, 0.0), V(x + out + 0.14, tall - 0.16, 0.0), 0.07, 0.08, c);
    k.beam("timber", V(x + 0.03, tall - 0.62, 0.0), V(x + out * 0.62, tall - 0.18, 0.0), 0.05, 0.06, c);
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let foot = V(x, 0.0, 0.0);
        k.beam("timber", foot + way * 0.32 + V(0.0, 0.02, 0.0), foot + way * 0.05 + V(0.0, 0.42, 0.0), 0.06, 0.07, c);
    }
    let (w, high, i) = (0.10, 0.36, k.iron().cell(0.015));
    let at = V(x + out, tall - 0.30 - high, 0.0);
    k.rod("iron", &arc(at + V(0.0, high + 0.055, 0.0), 0.055, -90.0, 270.0, 0.005, 24), i);
    k.moved(at, |k| {
        lamp(k, w, high, i);
        glow(k, V(0.0, high * 0.42, 0.0), 6.0);
    });
    k.solid_box(V(x, tall * 0.5, 0.0), V(0.06, tall * 0.5, 0.06));
}
/// Feuerstelle: Steinkreis, Scheite, Asche, mit brennendem Feuer
pub fn campfire(k: &mut Kit) {
    let r = k.size.x * 0.5;
    let n = times(TAU * r * 0.8, 0.24).max(6);
    for i in 0..n {
        let (a, own) = (TAU * i as f32 / n as f32 + 0.12 * k.s(), k.vary(r * 0.19, 0.25));
        let turn = Quat::from_rotation_y(k.s() * 3.0) * Quat::from_rotation_x(k.s() * 0.4);
        let (high, c) = (k.vary(k.size.y * 0.28, 0.25), k.stone());
        let at = V(a.cos() * (r - own), high * 0.7, a.sin() * (r - own));
        k.tilt("stone", at, V(own, high, own * 0.8), turn, c.round(own * 0.6).cell(0.03));
    }
    let ash = k.stone().moss(0.0).rough(0.02);
    k.spin("ash", &[(0.0, -0.02), (r * 0.7, -0.02), (r * 0.62, 0.025), (r * 0.3, 0.05), (0.0, 0.055)], ash);
    for i in 0..6 {
        let (a, c) = (TAU * i as f32 / 6.0 + 0.3 * k.s(), k.wood().rough(0.008));
        let (way, own) = (V(a.cos(), 0.0, a.sin()), k.vary(0.032, 0.2));
        let (foot, top) = (way * r * 0.52 + V(0.0, 0.05, 0.0), way * -0.05 + V(0.0, k.size.y * 0.9, 0.0));
        k.rod("charred", &[(foot, own), (top, own * 0.8)], c);
    }
    k.solid(Solid::Round(V(0.0, k.size.y * 0.25, 0.0), r * 0.95, k.size.y * 0.25));
    k.key(&format!("fire = {{ pos = [0, 0.05, 0], scale = {:.2} }}", r * 1.1));
}
/// Aufgeschichtete Steine als Wegmarke
pub fn cairn(k: &mut Kit) {
    let (r, n) = (k.size.x * 0.5, times(k.size.y, 0.17).max(3));
    let each = k.size.y / n as f32;
    for i in 0..n {
        let own = k.vary(r * (1.0 - 0.72 * i as f32 / n as f32), 0.08);
        let (dx, dz, c) = (k.s() * r * 0.10, k.s() * r * 0.10, k.stone());
        let turn = Quat::from_rotation_y(k.r() * 6.0) * k.lean(6.0);
        let (at, half) = (V(dx, each * (i as f32 + 0.5), dz), V(own, each * 0.56, own * 0.82));
        k.tilt("stone", at, half, turn, c.round(each * 0.42).rough(0.03 * r));
    }
    k.solid(Solid::Round(V(0.0, k.size.y * 0.5, 0.0), r * 0.75, k.size.y * 0.5));
}
/// Gemauerter Sockel mit Fuß und Platte
pub fn pedestal(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.stone());
    let (foot, cap) = (k.size.y * 0.16, k.size.y * 0.13);
    k.bar("stone", V(0.0, foot * 0.5, 0.0), V(h.x, foot * 0.5, h.z), c);
    let top = k.size.y - cap;
    courses(k, h.x * 0.84, h.z * 0.82, (foot, top), 0.26, |_, _| true);
    k.bar("stone", V(0.0, k.size.y - cap * 0.5, 0.0), V(h.x * 0.96, cap * 0.5, h.z * 0.96), c);
    k.solid_box(V(0.0, h.y, 0.0), h);
}
