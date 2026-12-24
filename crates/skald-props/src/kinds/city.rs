//! Straße heute: Betonsperre, Poller, Straßenlaterne, Müllbehälter.
use crate::{
    form::{arc, curve},
    kit::{Kit, Solid, row},
};
use glam::{Affine3A, Quat, Vec3};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Betonsperre einer Straße, unten breit
pub fn barrier(k: &mut Kit) {
    let (h, y) = (k.size * 0.5, k.size.y);
    let c = k.stone().round(0.02).rough(0.003 + 0.008 * k.wear).moss(0.0).cell(k.cell.min(0.045));
    let at = Affine3A::from_translation(V(0.0, h.y, 0.0));
    k.body("concrete", V(h.x, h.y, h.z), c, at, |p| {
        let t = p.y / y + 0.5;
        // Fuß, flache Schräge, steile Schräge
        let wide = if t < 0.10 {
            1.0
        } else if t < 0.40 {
            1.0 - (t - 0.10) / 0.30 * 0.42
        } else {
            0.58 - (t - 0.40) / 0.60 * 0.22
        };
        // Zwei Taschen für den Stapler
        let slot = (p.x.abs() - h.x * 0.45).abs() < h.x * 0.10 && t < 0.02;
        V(p.x, p.y + if slot { y * 0.09 } else { 0.0 }, p.z * wide)
    });
    for x in [-0.6, 0.6].map(|f| f * h.x) {
        let path: Vec<_> = arc(V(x, y - 0.012, 0.0), 0.045, 0.0, 180.0, 0.007, 12);
        k.rod("rust", &path, k.iron().cell(0.02));
    }
    k.solid_box(V(0.0, y * 0.2, 0.0), V(h.x, y * 0.2, h.z * 0.9));
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, h.z * 0.5));
}
/// Poller aus Gusseisen
pub fn bollard(k: &mut Kit) {
    let (r, y) = (k.size.x * 0.5, k.size.y);
    let line = [
        (0.0, -0.05),
        (1.0, -0.05),
        (1.0, 0.05),
        (0.80, 0.09),
        (0.72, 0.16),
        (0.62, 0.72),
        (0.80, 0.75),
        (0.80, 0.79),
        (0.60, 0.82),
        (0.74, 0.90),
        (0.62, 0.97),
        (0.30, 1.0),
        (0.0, 1.0),
    ];
    let c = k.iron().cell(k.cell.min(0.02)).rough(0.0015);
    k.spin("iron", &line.map(|(a, t)| (a * r, t * y)), c);
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), r * 0.8, y * 0.5));
}
/// Straßenlaterne mit Ausleger nach −z, ihr Licht fällt nach unten
pub fn street_lamp(k: &mut Kit) {
    let (y, c) = (k.size.y, k.iron());
    let (z, out) = (k.size.z * 0.5 - 0.12, k.size.z - 0.35);
    let foot = [(0.0, 0.0), (0.11, 0.0), (0.11, 0.7), (0.075, 0.76), (0.0, 0.76)];
    k.moved(V(0.0, 0.0, z), |k| k.spin("galvanized", &foot, c));
    k.bar("iron", V(0.0, 0.45, z - 0.108), V(0.045, 0.16, 0.006), c);
    let mast = [
        (V(0.0, 0.7, z), 0.062),
        (V(0.0, y * 0.5, z), 0.054),
        (V(0.0, y - 0.65, z), 0.045),
        (V(0.0, y - 0.18, z - out * 0.28), 0.038),
        (V(0.0, y - 0.05, z - out), 0.034),
    ];
    k.rod("galvanized", &curve(&mast, 7), c);
    let head = Affine3A::from_translation(V(0.0, y - 0.06, z - out - 0.16));
    k.body("steel_paint", V(0.13, 0.05, 0.28), c.round(0.04).cell(0.03), head, |p| {
        let w = 1.0 - 0.35 * (p.z / 0.28).max(0.0);
        V(p.x * w, p.y * w, p.z)
    });
    k.bar("lamp_glow", V(0.0, y - 0.112, z - out - 0.18), V(0.09, 0.006, 0.19), c.rough(0.0));
    k.solid(Solid::Round(V(0.0, y * 0.5, z), 0.07, y * 0.5));
    let pos = format!("[0, {:.2}, {:.2}]", y - 0.16, z - out - 0.18);
    k.key("glow = 1");
    k.key(&format!(
        "light = {{ kind = \"spot\", pos = {pos}, dir = [0, -1, 0], kelvin = 3000, power = 60, outer = 70, range = 24 }}"
    ));
}
/// Müllbehälter mit Rollen und schrägem Deckel
pub fn dumpster(k: &mut Kit) {
    let (h, c, w) = (k.size * 0.5, k.iron().round(0.012), 0.10);
    let (lo, back) = (w * 2.0 + 0.02, k.size.y - 0.05);
    let front = back - k.size.z * 0.22;
    let mid = (lo + back) * 0.5;
    k.body("steel_paint", V(h.x - 0.03, (back - lo) * 0.5, h.z - 0.03), c, Affine3A::IDENTITY, |p| {
        let t = p.y / (back - lo) + 0.5;
        let slope = front + (back - front) * (p.z / h.z * 0.5 + 0.5);
        // Unten schmaler, oben schräg abgeschnitten
        V(p.x, lo + t * (slope - lo), p.z * (0.86 + 0.14 * t))
    });
    for x in row(5, h.x - 0.12) {
        for s in [-1.0, 1.0] {
            let high = if s < 0.0 { front } else { back } - lo - 0.1;
            let lean = Quat::from_rotation_x(s * (0.14 * h.z / (mid - lo).max(0.2)) * 0.5);
            k.tilt("steel_paint", V(x, lo + 0.05 + high * 0.5, s * h.z * 0.945), V(0.03, high * 0.5, 0.018), lean, c);
        }
    }
    let lid = Quat::from_rotation_x(-(back - front).atan2(k.size.z));
    for s in [-1.0, 1.0] {
        let at = V(s * h.x * 0.5, (front + back) * 0.5 + 0.03, 0.0);
        let half = V(h.x * 0.5 - 0.006, 0.014, h.z * 1.02);
        k.tilt("plastic", at, half, lid, c.round(0.01));
        for x in [-0.55, 0.0, 0.55] {
            let rib = V(0.02, 0.012, h.z * 0.9);
            k.tilt("plastic", at + V(x * h.x * 0.5, 0.02, 0.0), rib, lid, c);
        }
        k.pole(
            "steel_paint",
            V(s * (h.x - 0.02), mid + 0.1, -h.z * 0.4),
            V(s * (h.x + 0.05), mid + 0.1, -h.z * 0.4),
            0.02,
            c,
        );
        for z in [-0.62, 0.62].map(|f| f * h.z) {
            let x = s * (h.x - 0.16);
            k.pole("rubber", V(x - 0.022, w, z), V(x + 0.022, w, z), w, c.round(0.012));
            k.bar("galvanized", V(x, w * 2.0, z), V(0.05, 0.012, 0.06), c);
            for e in [-1.0, 1.0] {
                k.bar("galvanized", V(x + e * 0.034, w * 1.45, z), V(0.004, w * 0.55, 0.03), c);
            }
        }
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x - 0.02, h.y, h.z));
}
