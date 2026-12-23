//! Ein Kart mit Mensch am Lenkrad, seine Räder, und was an der Strecke steht. Ursprung am Boden mitten zwischen den
//! Achsen, vorn ist −z. Maße wie `preset = "kart"`: Radstand 1,05 m, Räder mit 0,132 und 0,139 m Halbmesser.
use super::mesh::{close, grid, vert};
use super::parts::{ring, slab, tube, turned};
use super::solid::cube;
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Weiche Hülle um `at`: `p` 2 ist ein Ei, 5 ein Kasten mit runden Kanten. `bend` verformt sie, bezogen auf [−1, 1]³
fn shell(m: &mut RawMesh, mat: &str, at: Vec3, half: Vec3, p: f32, bend: impl Fn(Vec3) -> Vec3 + Sync) {
    cube(m, mat, 14, |c| {
        let long = c.abs().powf(p).element_sum().powf(1.0 / p);
        vert(at + bend(c / long) * half, c, [1.0, 0.0, 0.5, 0.0])
    });
}
/// Glied aus zwei Rohren mit runder Beuge
fn limb(m: &mut RawMesh, mat: &str, [a, b, c]: [Vec3; 3], [ra, rb, rc]: [f32; 3]) {
    tube(m, mat, a, b, ra, rb, 14);
    tube(m, mat, b, c, rb, rc, 14);
    for (p, r) in [(a, ra), (b, rb)] {
        shell(m, mat, p, Vec3::splat(r * 1.04), 2.0, |q| q);
    }
}
pub fn kart() -> RawMesh {
    let mut m = RawMesh::default();
    chassis(&mut m);
    engine(&mut m);
    driver(&mut m);
    m
}
fn chassis(m: &mut RawMesh) {
    for s in [-1.0, 1.0] {
        tube(m, "steel", V(0.25 * s, 0.075, -0.78), V(0.31 * s, 0.075, 0.0), 0.015, 0.015, 10);
        tube(m, "steel", V(0.31 * s, 0.075, 0.0), V(0.29 * s, 0.085, 0.76), 0.015, 0.015, 10);
        // Achsschenkel und Lenkstange
        tube(m, "steel", V(0.27 * s, 0.10, -0.525), V(0.50 * s, 0.132, -0.525), 0.017, 0.02, 10);
        tube(m, "steel", V(0.05 * s, 0.13, -0.43), V(0.47 * s, 0.12, -0.44), 0.008, 0.008, 8);
        // Seitenkasten, hinten höher als vorn
        shell(m, "paint", V(0.485 * s, 0.155, 0.0), V(0.125, 0.085, 0.34), 3.6, |q| {
            V(q.x * (1.0 - 0.18 * (q.z * -0.5 + 0.5)), q.y * (0.82 + 0.25 * q.z) + 0.12 * q.z, q.z)
        });
        shell(m, "stripe", V(0.525 * s, 0.158, 0.03), V(0.09, 0.028, 0.29), 4.0, |q| q + V(0.0, 0.3 * q.z, 0.0));
        // Hinterer Stoßfänger
        shell(m, "rubber", V(0.60 * s, 0.13, 0.83), V(0.13, 0.095, 0.05), 3.5, |q| q);
    }
    for z in [-0.62, -0.2, 0.3, 0.7] {
        tube(m, "steel", V(-0.30, 0.075, z), V(0.30, 0.075, z), 0.013, 0.013, 10);
    }
    tube(m, "steel", V(-0.56, 0.139, 0.525), V(0.56, 0.139, 0.525), 0.02, 0.02, 14);
    slab(m, "rubber", V(0.0, 0.055, -0.33), V(0.25, 0.006, 0.44), 0.004);
    slab(m, "rubber", V(0.0, 0.125, 0.85), V(0.62, 0.045, 0.022), 0.02);
    // Bug: die Enden ziehen nach hinten, die Mitte steigt an
    let nose = |q: Vec3| V(q.x, q.y + 0.25 * (1.0 - q.x * q.x) * (1.0 + q.z), q.z + 1.35 * q.x.powi(2));
    shell(m, "paint", V(0.0, 0.125, -0.92), V(0.50, 0.085, 0.13), 3.2, nose);
    shell(m, "stripe", V(0.0, 0.118, -0.935), V(0.46, 0.022, 0.124), 3.2, |q| V(q.x, q.y, q.z + 1.2 * q.x.powi(2)));
    // Schild mit der Nummer vor dem Lenkrad
    let lean = Mat3::from_rotation_x(-0.62);
    turned(m, "paint", V(0.0, 0.40, -0.545), V(0.125, 0.19, 0.014), 0.012, lean);
    turned(m, "stripe", V(0.0, 0.43, -0.548), V(0.09, 0.085, 0.017), 0.012, lean);
    tube(m, "steel", V(0.0, 0.10, -0.52), V(0.0, 0.50, -0.20), 0.011, 0.011, 10);
    let axis = V(0.0, 0.62, 0.62);
    ring(m, "rubber", V(0.0, 0.53, -0.178), axis, 0.135, 0.014, 40);
    slab(m, "steel", V(0.0, 0.522, -0.183), V(0.12, 0.006, 0.014), 0.004);
    // Sitzschale
    let seat = Mat3::from_rotation_x(0.42);
    turned(m, "seat", V(0.0, 0.345, 0.45), V(0.19, 0.26, 0.016), 0.014, seat);
    slab(m, "seat", V(0.0, 0.10, 0.20), V(0.18, 0.016, 0.20), 0.014);
    for s in [-1.0, 1.0] {
        turned(m, "seat", V(0.195 * s, 0.24, 0.32), V(0.014, 0.13, 0.17), 0.012, seat);
    }
}
fn engine(m: &mut RawMesh) {
    slab(m, "metal", V(0.33, 0.17, 0.38), V(0.075, 0.075, 0.10), 0.02);
    for k in 0..7 {
        slab(m, "metal", V(0.33, 0.255 + 0.021 * k as f32, 0.35), V(0.066, 0.006, 0.066), 0.004);
    }
    tube(m, "metal", V(0.33, 0.24, 0.35), V(0.33, 0.42, 0.35), 0.045, 0.04, 18);
    // Kettenschutz, Auspuff, Ansaugkasten, Kühler links
    slab(m, "rubber", V(0.24, 0.17, 0.46), V(0.012, 0.07, 0.13), 0.01);
    tube(m, "metal", V(0.33, 0.30, 0.41), V(0.40, 0.24, 0.62), 0.022, 0.03, 14);
    tube(m, "metal", V(0.40, 0.24, 0.62), V(0.24, 0.24, 0.80), 0.045, 0.034, 18);
    tube(m, "metal", V(0.24, 0.24, 0.80), V(0.12, 0.26, 0.86), 0.022, 0.02, 14);
    shell(m, "rubber", V(0.31, 0.33, 0.20), V(0.055, 0.07, 0.08), 4.0, |q| q);
    turned(m, "metal", V(-0.36, 0.30, 0.22), V(0.022, 0.15, 0.13), 0.012, Mat3::from_rotation_z(0.25));
}
fn driver(m: &mut RawMesh) {
    let back = |q: Vec3| V(q.x * (0.80 + 0.24 * q.y), q.y, q.z + 0.55 * q.y);
    shell(m, "suit", V(0.0, 0.44, 0.29), V(0.185, 0.29, 0.115), 2.7, back);
    shell(m, "stripe", V(0.0, 0.475, 0.285), V(0.18, 0.035, 0.121), 3.0, |q| V(q.x, q.y, q.z + 0.1));
    for s in [-1.0, 1.0] {
        let arm = [V(0.19 * s, 0.655, 0.34), V(0.30 * s, 0.50, 0.08), V(0.135 * s, 0.545, -0.14)];
        limb(m, "suit", arm, [0.062, 0.048, 0.036]);
        shell(m, "rubber", V(0.13 * s, 0.548, -0.17), V(0.036, 0.042, 0.048), 2.4, |q| q);
        let leg = [V(0.10 * s, 0.20, 0.16), V(0.17 * s, 0.375, -0.27), V(0.15 * s, 0.15, -0.60)];
        limb(m, "suit", leg, [0.088, 0.066, 0.046]);
        shell(m, "rubber", V(0.15 * s, 0.135, -0.665), V(0.042, 0.075, 0.095), 2.6, |q| q);
    }
    tube(m, "suit", V(0.0, 0.70, 0.36), V(0.0, 0.80, 0.33), 0.062, 0.055, 16);
    let head = V(0.0, 0.905, 0.30);
    // Helm: Kinn vor, Hinterkopf rund
    let helmet = |q: Vec3| V(q.x, q.y, q.z * (1.0 + 0.12 * (0.2 - q.y).max(0.0)) - 0.10 * (0.1 - q.y).max(0.0));
    shell(m, "helmet", head, V(0.127, 0.142, 0.155), 2.15, helmet);
    shell(m, "stripe", head + V(0.0, 0.004, 0.0), V(0.030, 0.142, 0.156), 2.1, |q| q);
    // Visier: ein Stück einer etwas größeren Hülle
    let from = grid(m, "visor", 20, 8, false, |u, v| {
        let (a, b) = ((u - 0.5) * 2.5, (v - 0.36) * 0.86);
        let d = V(a.sin() * b.cos(), b.sin(), -a.cos() * b.cos());
        vert(head + d * V(0.131, 0.146, 0.160), d, [1.0, 0.0, 0.5, 0.0])
    });
    m.smooth(from);
}

/// Rad mit der Achse entlang x, seine Außenseite zeigt nach +x
fn wheel(r: f32, wide: f32) -> RawMesh {
    let mut m = RawMesh::default();
    let hub = r * 0.52;
    let from = grid(&mut m, "tyre", 48, 20, true, |u, t| {
        let ((s, c), (b, a)) = ((u * TAU).sin_cos(), (t * TAU).sin_cos());
        // Flacher Querschnitt mit runden Schultern
        let k = (a.abs().powi(4) + b.abs().powi(4)).powf(-0.25);
        let (x, y) = (b * k * wide * 0.5, (hub + r) * 0.5 + a * k * (r - hub) * 0.5);
        vert(V(x, c * y, s * y), V(0.0, c, s), [1.0, 0.0, 0.5, 0.0])
    });
    close(&mut m, from);
    let half = wide * 0.5;
    for (x, d) in [(half * 0.92, 1.0), (-half * 0.92, -1.0)] {
        ring(&mut m, "metal", V(x, 0.0, 0.0), Vec3::X * d, hub * 0.98, 0.009, 40);
    }
    tube(&mut m, "metal", V(half * 0.1, 0.0, 0.0), V(half * 0.35, 0.0, 0.0), hub, hub, 40);
    tube(&mut m, "metal", V(-half * 0.8, 0.0, 0.0), V(half * 0.72, 0.0, 0.0), r * 0.19, r * 0.17, 20);
    for k in 0..5 {
        let (s, c) = (k as f32 / 5.0 * TAU).sin_cos();
        let turn = Mat3::from_rotation_x(k as f32 / 5.0 * TAU);
        turned(&mut m, "metal", V(half * 0.45, c * hub * 0.6, s * hub * 0.6), V(0.010, hub * 0.38, 0.013), 0.006, turn);
        let nut = |x: f32| V(half * x, c * r * 0.1, s * r * 0.1);
        tube(&mut m, "steel", nut(0.7), nut(0.8), 0.006, 0.005, 6);
    }
    m
}
pub fn kart_front() -> RawMesh {
    wheel(0.132, 0.12)
}
pub fn kart_rear() -> RawMesh {
    wheel(0.139, 0.20)
}

/// Tor über Start und Ziel, 13 m breit: Gitterträger auf zwei Beinen, ein Band mit Karos
pub fn gantry() -> RawMesh {
    let mut m = RawMesh::default();
    let (half, top) = (6.6, 4.6);
    for s in [-1.0, 1.0] {
        for (dx, dz) in [(-0.16, -0.16), (0.16, -0.16), (-0.16, 0.16), (0.16, 0.16)] {
            let x = half * s + dx;
            tube(&mut m, "steel", V(x, 0.0, dz), V(x, top + 0.45, dz), 0.026, 0.026, 10);
        }
        slab(&mut m, "concrete", V(half * s, 0.12, 0.0), V(0.42, 0.14, 0.42), 0.02);
        for k in 0..8 {
            let (y, d) = (0.3 + 0.55 * k as f32, if k % 2 == 0 { 0.16 } else { -0.16 });
            for z in [-0.16, 0.16] {
                tube(&mut m, "steel", V(half * s - d, y, z), V(half * s + d, y + 0.55, z), 0.012, 0.012, 6);
            }
        }
    }
    for (y, z) in [(top, -0.16), (top, 0.16), (top + 0.42, -0.16), (top + 0.42, 0.16)] {
        tube(&mut m, "steel", V(-half, y, z), V(half, y, z), 0.026, 0.026, 10);
    }
    for k in 0..24 {
        let (x, d) = (-half + 0.55 * k as f32, if k % 2 == 0 { 0.42 } else { -0.42 });
        let y = if d > 0.0 { top } else { top + 0.42 };
        tube(&mut m, "steel", V(x, y, 0.16), V(x + 0.55, y + d, 0.16), 0.012, 0.012, 6);
    }
    for k in 0..36 {
        for row in 0..2 {
            let mat = if (k + row) % 2 == 0 { "stripe" } else { "rubber" };
            let at = V(-5.95 + 0.34 * k as f32, top + 0.04 + 0.34 * row as f32, -0.2);
            slab(&mut m, mat, at, V(0.17, 0.17, 0.012), 0.002);
        }
    }
    // Fünf Lampen für den Start
    for k in -2..=2 {
        let x = 0.42 * k as f32;
        slab(&mut m, "rubber", V(x, top - 0.24, 0.0), V(0.17, 0.2, 0.09), 0.03);
        tube(&mut m, "lit", V(x, top - 0.24, 0.08), V(x, top - 0.24, 0.115), 0.115, 0.10, 24);
    }
    m
}
/// Leitkegel, 0,5 m
pub fn cone() -> RawMesh {
    let mut m = RawMesh::default();
    slab(&mut m, "rubber", V(0.0, 0.02, 0.0), V(0.17, 0.02, 0.17), 0.012);
    for (mat, a, b) in [("paint", 0.04, 0.2), ("stripe", 0.2, 0.33), ("paint", 0.33, 0.5)] {
        let r = |y: f32| 0.135 - 0.21 * y;
        tube(&mut m, mat, V(0.0, a, 0.0), V(0.0, b, 0.0), r(a), r(b), 24);
    }
    m
}
