//! Türen und Fenster. Sie stehen in z = 0, ihre Außenseite schaut nach −z.
use crate::kit::{Kit, row, times};
use glam::Vec3;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Rahmen aus zwei Pfosten und Sturz, `b` breit
fn frame(k: &mut Kit, mat: &str, b: f32) {
    let (h, c) = (k.size * 0.5, k.wood());
    for s in [-1.0, 1.0] {
        k.bar(mat, V(s * (h.x - b * 0.5), h.y - b * 0.5, 0.0), V(b * 0.5, h.y - b * 0.5, h.z), c);
    }
    k.bar(mat, V(0.0, k.size.y - b * 0.5, 0.0), V(h.x + 0.03, b * 0.5, h.z + 0.012), c);
}
/// Brettertür mit Eisenbändern in ihrem Rahmen. Das Blatt dreht sich um seine Angel
pub fn door(k: &mut Kit) {
    let (h, b) = (k.size * 0.5, 0.11);
    frame(k, "timber", b);
    let c = k.wood();
    k.bar("stone", V(0.0, 0.015, 0.0), V(h.x - b, 0.03, h.z + 0.04), k.stone());
    for s in [-1.0, 1.0] {
        k.solid_box(V(s * (h.x - b * 0.5), h.y, 0.0), V(b * 0.5, h.y, h.z));
    }
    k.solid_box(V(0.0, k.size.y - b * 0.5, 0.0), V(h.x, b * 0.5, h.z));
    let (wide, high) = (k.size.x - 2.0 * b - 0.016, k.size.y - b - 0.06);
    k.next_part("leaf", V(-h.x + b + 0.008, 0.05, 0.0));
    let (n, t) = (times(wide, 0.17).max(3), 0.02);
    for x in row(n, wide * 0.5) {
        let (dz, turn) = (k.s() * 0.0015, k.lean(0.15));
        let half = V(wide * 0.5 / n as f32 - 0.0015, high * 0.5, t);
        k.tilt("timber", V(wide * 0.5 + x, high * 0.5, dz), half, turn, c);
    }
    let i = k.iron();
    for y in [high * 0.16, high * 0.84] {
        k.bar("timber", V(wide * 0.5, y, t + 0.014), V(wide * 0.47, 0.055, 0.014), c);
        // Langband mit Spitze
        k.body("iron", V(wide * 0.40, 0.024, 0.003), i, at(wide * 0.41, y, -t - 0.004), |p| {
            let tip = (p.x / (wide * 0.40) - 0.8).max(0.0) * 5.0;
            V(p.x, p.y * (1.0 - 0.9 * tip * tip), p.z)
        });
        k.pole("iron", V(0.0, y - 0.05, -t - 0.006), V(0.0, y + 0.05, -t - 0.006), 0.012, i);
        for x in [0.14, 0.42, 0.66].map(|x| x * wide) {
            stud(k, V(x, y, -t - 0.007), 0.009);
        }
    }
    k.beam("timber", V(0.08, high * 0.21, t + 0.014), V(wide - 0.08, high * 0.79, t + 0.014), 0.026, 0.10, c);
    // Ring zum Ziehen und Schild dahinter
    let grip = V(wide - 0.09, high * 0.48, -t - 0.006);
    k.bar("iron", grip, V(0.032, 0.075, 0.004), i);
    stud(k, grip + V(0.0, 0.03, -0.008), 0.014);
    let ring = crate::form::arc(grip + V(0.0, -0.018, -0.016), 0.045, 90.0, 450.0, 0.006, 24);
    k.rod("iron", &ring, i.cell(0.012));
    k.solid_box(V(wide * 0.5, high * 0.5, 0.0), V(wide * 0.5, high * 0.5, t + 0.012));
    k.key("parts.door = { turn = 95, use = \"Open\" }");
}
fn at(x: f32, y: f32, z: f32) -> glam::Affine3A {
    glam::Affine3A::from_translation(V(x, y, z))
}
/// Nagelkopf auf einer Fläche, die nach −z schaut
fn stud(k: &mut Kit, p: Vec3, r: f32) {
    let c = k.iron().cell(r);
    let turn = glam::Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    k.inside(glam::Affine3A::from_rotation_translation(turn, p), |k| {
        k.spin("iron", &[(0.0, -r * 0.3), (r, 0.0), (r * 0.75, r * 0.45), (0.0, r * 0.65)], c);
    });
}
/// Gestrichene Tür mit vier Füllungen und Klinke
pub fn door_panel(k: &mut Kit) {
    let (h, b) = (k.size * 0.5, 0.09);
    frame(k, "painted", b);
    for s in [-1.0, 1.0] {
        k.solid_box(V(s * (h.x - b * 0.5), h.y, 0.0), V(b * 0.5, h.y, h.z));
    }
    let (wide, high) = (k.size.x - 2.0 * b - 0.01, k.size.y - b - 0.02);
    k.next_part("leaf", V(-h.x + b + 0.005, 0.01, 0.0));
    let (c, t, rim) = (k.wood().rough(0.001), 0.02, 0.11);
    let (mid, lock) = (wide * 0.5, high * 0.46);
    for x in [rim * 0.5, wide - rim * 0.5] {
        k.bar("painted", V(x, high * 0.5, 0.0), V(rim * 0.5, high * 0.5, t), c);
    }
    let rails = [(0.12, 0.12), (lock, 0.09), (high - 0.06, 0.06)];
    for (y, half) in rails {
        k.bar("painted", V(mid, y, 0.0), V(mid - rim + 0.002, half, t * 0.98), c);
    }
    for w in rails.windows(2) {
        let (lo, hi) = (w[0].0 + w[0].1, w[1].0 - w[1].1);
        let y = (lo + hi) * 0.5;
        k.bar("painted", V(mid, y, 0.0), V(0.045, (hi - lo) * 0.5 + 0.002, t * 0.96), c);
        for s in [-1.0, 1.0] {
            let half = V((mid - rim - 0.045) * 0.5, (hi - lo) * 0.5, 0.007);
            let p = V(mid + s * (0.045 + half.x), y, 0.0);
            k.bar("painted", p, half + V(0.002, 0.002, 0.0), c);
            // Erhabene Mitte mit breiter Fase
            k.bar("painted", p, half - V(0.035, 0.035, -0.006), c.round(0.012));
        }
    }
    let i = k.iron();
    for s in [-1.0, 1.0] {
        let p = V(wide - 0.055, lock + 0.06, s * (t + 0.003));
        k.bar("brass", p - V(0.0, 0.03, 0.0), V(0.021, 0.10, 0.003), i);
        k.pole("brass", p, p + V(0.0, 0.0, s * 0.045), 0.009, i);
        let turn = p + V(0.0, 0.0, s * 0.045);
        let path = crate::form::curve(
            &[(turn, 0.010), (turn + V(-0.06, 0.004, 0.0), 0.009), (turn - V(0.12, 0.0, 0.0), 0.008)],
            5,
        );
        k.rod("brass", &path, i.cell(0.015));
    }
    k.solid_box(V(mid, high * 0.5, 0.0), V(mid, high * 0.5, t));
    k.key("parts.door = { turn = 95, use = \"Open\" }");
}
/// Sprossenfenster mit Bank und Läden
pub fn window(k: &mut Kit) {
    let (h, b, c) = (k.size * 0.5, 0.06, k.wood());
    frame(k, "painted", b);
    k.bar("painted", V(0.0, b * 0.5, 0.0), V(h.x - b, b * 0.5, h.z), c);
    k.bar("stone", V(0.0, -0.028, -0.05), V(h.x + 0.05, 0.03, h.z + 0.05), k.stone());
    let (x, y) = (h.x - b, h.y - b);
    // Zwei Flügel mit Sprossen, dahinter je Feld eine Scheibe
    for s in [-1.0, 1.0] {
        let (mid, half) = (s * x * 0.5, x * 0.5 - 0.002);
        for e in [-1.0, 1.0] {
            k.bar("painted", V(mid + e * (half - 0.02), h.y, -0.012), V(0.02, y - 0.002, 0.018), c);
            k.bar("painted", V(mid, h.y + e * (y - 0.022), -0.012), V(half - 0.04, 0.02, 0.0175), c);
        }
        let n = times((y - 0.04) * 2.0, 0.36);
        let field = (y - 0.042) / n as f32;
        for (i, at) in row(n, y - 0.042).enumerate() {
            if i > 0 {
                k.bar("painted", V(mid, h.y + at - field, -0.012), V(half - 0.038, 0.009, 0.013), c);
            }
            k.pane("pane", V(mid, h.y + at, -0.008), half - 0.036, field);
        }
        // Laden, offen an der Wand
        let (sx, wide) = (s * (h.x + x * 0.5 + 0.03), x * 0.5);
        for e in [-1.0, 1.0] {
            k.bar("painted", V(sx + e * (wide - 0.03), h.y, -h.z - 0.02), V(0.03, h.y - 0.01, 0.014), c);
            k.bar("painted", V(sx, h.y + e * (h.y - 0.045), -h.z - 0.02), V(wide - 0.06, 0.035, 0.0135), c);
        }
        let slats = times(k.size.y - 0.16, 0.055);
        let turn = glam::Quat::from_rotation_x(0.6);
        for at in row(slats, h.y - 0.08) {
            k.tilt("painted", V(sx, h.y + at, -h.z - 0.02), V(wide - 0.058, 0.026, 0.004), turn, c);
        }
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, h.z));
}
