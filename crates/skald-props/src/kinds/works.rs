//! Aus der Fabrik: Container, Ölfass, Rohre, Stahlgeländer, Träger.
use crate::{
    form::{arc, curve},
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Trapezwelle −1..1, eine Periode je Einheit
fn ribs(x: f32) -> f32 {
    ((((x - x.floor()) - 0.5).abs() * 4.0 - 1.0) * 2.2).clamp(-1.0, 1.0)
}
/// Wellblech in der Ebene x-y um `at`, Wellen laufen senkrecht. `deep`: halbe Tiefe
fn sheet(k: &mut Kit, mat: &str, at: Vec3, half: Vec3, wave: f32, deep: f32) {
    let c = k.iron();
    let c = c.rough(0.0).round(0.0008).tight(wave / 12.0 / c.cell, 3.0, 1.0);
    k.body(mat, V(half.x, half.y, 0.0015), c, Affine3A::from_translation(at), |p| {
        V(p.x, p.y, p.z + deep * ribs(p.x / wave))
    });
}
/// Frachtcontainer, die Türen schauen nach −z
pub fn container(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.iron().round(0.008));
    let (p, y) = (0.075, k.size.y);
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.bar("steel_paint", V(sx * (h.x - p), h.y, sz * (h.z - p)), V(p, h.y - 0.11, p), c);
        for e in [0.06, y - 0.06] {
            k.bar("steel_paint", V(sx * (h.x - 0.085), e, sz * (h.z - 0.085)), V(0.09, 0.06, 0.09), c);
            // Löcher der Eckbeschläge, als dunkle Einlage
            k.bar("rubber", V(sx * (h.x + 0.003), e, sz * (h.z - 0.09)), V(0.003, 0.028, 0.045), c);
            k.bar("rubber", V(sx * (h.x - 0.09), e, sz * (h.z + 0.003)), V(0.045, 0.028, 0.003), c);
        }
    }
    for e in [0.10, y - 0.06] {
        for s in [-1.0, 1.0] {
            k.bar("steel_paint", V(s * (h.x - 0.05), e, 0.0), V(0.045, 0.055, h.z - 2.0 * p), c);
            k.bar("steel_paint", V(0.0, e, s * (h.z - 0.05)), V(h.x - 2.0 * p, 0.055, 0.045), c);
        }
    }
    let (mid, high) = (y * 0.5 + 0.02, h.y - 0.13);
    for s in [-1.0, 1.0] {
        k.turned(s * 90.0, |k| {
            sheet(k, "steel_paint", V(0.0, mid, h.x - 0.055), V(h.z - 0.14, high, 0.0), 0.28, 0.018)
        });
    }
    sheet(k, "steel_paint", V(0.0, mid, h.z - 0.055), V(h.x - 0.14, high, 0.0), 0.25, 0.018);
    let roof = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2);
    k.inside(Affine3A::from_rotation_translation(roof, V(0.0, y - 0.05, 0.0)), |k| {
        sheet(k, "steel_paint", Vec3::ZERO, V(h.z - 0.09, h.x - 0.09, 0.0), 0.21, 0.010);
    });
    k.bar("timber", V(0.0, 0.16, 0.0), V(h.x - 0.08, 0.014, h.z - 0.08), k.wood());
    // Zwei Türflügel mit Riegelstangen
    let wide = (h.x - 0.15) * 0.5;
    for s in [-1.0, 1.0] {
        let (x, z) = (s * (wide + 0.005), -h.z + 0.055);
        k.bar("steel_paint", V(x, mid, z), V(wide - 0.002, high, 0.018), c);
        for at in row(3, high) {
            k.bar("steel_paint", V(x, mid + at, z - 0.018), V(wide * 0.86, high * 0.26, 0.010), c.round(0.012));
        }
        for e in [-0.42, 0.42] {
            let at = V(x + e * wide, 0.0, z - 0.055);
            k.pole("galvanized", at + V(0.0, 0.12, 0.0), at + V(0.0, y - 0.10, 0.0), 0.017, c);
            for f in [0.12, 0.38, 0.62, 0.88] {
                k.bar("galvanized", at + V(0.0, y * f, 0.018), V(0.035, 0.028, 0.012), c);
            }
            let grip = at + V(0.0, y * 0.42, -0.022);
            k.beam("galvanized", grip, grip + V(s * 0.28, -0.02, 0.0), 0.010, 0.030, c);
        }
        for f in [0.10, 0.37, 0.63, 0.90] {
            k.pole(
                "steel_paint",
                V(s * (h.x - 0.02), y * f - 0.07, -h.z + 0.02),
                V(s * (h.x - 0.02), y * f + 0.07, -h.z + 0.02),
                0.018,
                c,
            );
        }
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Ölfass mit zwei Sicken
pub fn drum(k: &mut Kit) {
    let (r, y) = (k.size.x * 0.5 - 0.004, k.size.y);
    let c = k.iron().rough(0.003 * k.wear).round(0.003).tight(1.0, 0.7, 1.0);
    let mut line = vec![(0.0, 0.014), (r - 0.014, 0.014), (r - 0.012, 0.0), (r, 0.0), (r, 0.018), (r - 0.007, 0.024)];
    for f in [0.35, 0.65] {
        line.extend(
            [(-0.022, 0.0), (-0.010, 0.010), (0.0, 0.011), (0.010, 0.010), (0.022, 0.0)]
                .map(|(d, o)| (r - 0.007 + o, y * f + d)),
        );
    }
    line.extend([
        (r - 0.007, y - 0.024),
        (r, y - 0.018),
        (r, y),
        (r - 0.012, y),
        (r - 0.014, y - 0.014),
        (0.0, y - 0.014),
    ]);
    // Eine Delle von der Seite, je älter, desto tiefer
    let (a0, y0, deep) = (k.r() * TAU, y * (0.35 + 0.3 * k.r()), 0.10 * k.wear);
    k.wheel("steel_paint", &line, c, |a, h| {
        let d = (a - a0 + 9.0 * std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        1.0 - deep * (-(d * 2.2).powi(2) - ((h - y0) / (y * 0.16)).powi(2)).exp()
    });
    for (x, wide) in [(r * 0.66, 0.030), (-r * 0.70, 0.016)] {
        k.moved(V(x, y - 0.015, 0.0), |k| {
            k.spin(
                "galvanized",
                &[(0.0, 0.0), (wide, 0.0), (wide, 0.010), (wide * 0.6, 0.012), (0.0, 0.011)],
                c.cell(0.01),
            );
        });
    }
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), r, y * 0.5));
}
/// Flansch mit Schrauben: Mitte, Achse
fn flange(k: &mut Kit, at: Vec3, way: Vec3, r: f32) {
    let c = k.iron();
    k.inside(Affine3A::from_rotation_translation(crate::form::upright(way), at), |k| {
        let t = 0.012 + r * 0.05;
        let big = r * 1.38 + 0.01;
        k.spin("galvanized", &[(0.0, -t), (big, -t), (big, t), (0.0, t)], c);
        let n = if r > 0.12 { 12 } else { 8 };
        for i in 0..n {
            let (s, co) = (TAU * i as f32 / n as f32).sin_cos();
            let (p, own) = (V(co, 0.0, s) * r * 1.22, 0.10 * r);
            k.pole("galvanized", p - Vec3::Y * (t + own * 0.8), p + Vec3::Y * (t + own * 0.8), own, c.cell(own));
        }
    });
}
/// Gerades Rohr an x entlang mit Flanschen
pub fn pipe(k: &mut Kit) {
    let (h, r, c) = (k.size.x * 0.5, k.size.y.min(k.size.z) * 0.5 / 1.42, k.iron());
    let y = k.size.y * 0.5;
    k.pole("galvanized", V(-h + 0.005, y, 0.0), V(h - 0.005, y, 0.0), r, c);
    for s in [-1.0, 1.0] {
        flange(k, V(s * (h - 0.012 - r * 0.05), y, 0.0), Vec3::X, r);
    }
    k.solid_box(V(0.0, y, 0.0), V(h, r, r));
}
/// Rohrbogen um 90 Grad: von −x nach +y
pub fn pipe_bend(k: &mut Kit) {
    let (w, tall, c) = (k.size.x, k.size.y, k.iron());
    let r = k.size.z * 0.5 / 1.42;
    let big = (w.min(tall) - r * 1.5).max(r * 1.2);
    let (x, y) = (w * 0.5 - r * 1.4, r * 1.4);
    let mut path = vec![(V(-w * 0.5 + 0.005, y, 0.0), r)];
    path.extend(arc(V(x - big, y + big, 0.0), big, -90.0, 0.0, r, 18));
    path.push((V(x, tall - 0.005, 0.0), r));
    k.rod("galvanized", &path, c);
    let t = 0.012 + r * 0.05;
    flange(k, V(-w * 0.5 + t, y, 0.0), Vec3::X, r);
    flange(k, V(x, tall - t, 0.0), Vec3::Y, r);
    k.solid(Solid::Mesh);
}
/// Stahlgeländer an x entlang: Pfosten, Handlauf mit runden Enden, zwei Knieläufe, Fußblech
pub fn railing(k: &mut Kit) {
    let (h, y, c) = (k.size.x * 0.5, k.size.y, k.iron());
    let (r, x) = (0.021, h - 0.03);
    let bow = [
        (V(-x, 0.0, 0.0), r),
        (V(-x, y - 0.14, 0.0), r),
        (V(-x + 0.03, y - 0.05, 0.0), r),
        (V(-x + 0.13, y - r, 0.0), r),
        (V(x - 0.13, y - r, 0.0), r),
        (V(x - 0.03, y - 0.05, 0.0), r),
        (V(x, y - 0.14, 0.0), r),
        (V(x, 0.0, 0.0), r),
    ];
    k.rod("steel_paint", &curve(&bow, 5), c.cell(0.05));
    let n = times(k.size.x, 1.5);
    for i in 0..=n {
        let at = x * (2.0 * i as f32 / n as f32 - 1.0);
        if i > 0 && i < n {
            k.pole("steel_paint", V(at, 0.0, 0.0), V(at, y - r, 0.0), r, c);
        }
        k.bar("steel_paint", V(at, 0.006, 0.0), V(0.05, 0.006, 0.05), c);
        for (dx, dz) in [(-1.0, -1.0), (1.0, 1.0)] {
            let p = V(at + dx * 0.036, 0.0, dz * 0.036);
            k.pole("galvanized", p, p + V(0.0, 0.026, 0.0), 0.008, c.cell(0.01));
        }
    }
    for f in [0.36, 0.67] {
        k.pole("steel_paint", V(-x, y * f, 0.0), V(x, y * f, 0.0), 0.014, c);
    }
    k.bar("steel_paint", V(0.0, 0.085, 0.024), V(x, 0.06, 0.003), c);
    k.solid_box(V(0.0, y * 0.5, 0.0), V(h, y * 0.5, 0.04));
}
/// Doppel-T-Träger an x entlang mit Kopfplatten
pub fn girder(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.iron().round(0.004));
    let t = (k.size.y * 0.035).clamp(0.006, 0.02);
    for y in [t, k.size.y - t] {
        k.bar("rust", V(0.0, y, 0.0), V(h.x - 0.012, t, h.z), c);
    }
    k.bar("rust", V(0.0, h.y, 0.0), V(h.x - 0.012, h.y - 2.0 * t, t * 0.7), c);
    for s in [-1.0, 1.0] {
        k.bar("rust", V(s * (h.x - 0.006), h.y, 0.0), V(0.006, h.y, h.z), c);
        for (y, z) in [(0.25, -0.6), (0.75, -0.6), (0.25, 0.6), (0.75, 0.6)] {
            let p = V(s * h.x, y * k.size.y, z * h.z);
            k.pole("rust", p, p + V(s * 0.014, 0.0, 0.0), 0.014, c.cell(0.015));
        }
    }
    let ribs = times(k.size.x, 1.6);
    for i in 1..ribs {
        let x = h.x * (2.0 * i as f32 / ribs as f32 - 1.0);
        k.bar("rust", V(x, h.y, 0.0), V(0.005, h.y - 2.0 * t, h.z * 0.94), c);
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
