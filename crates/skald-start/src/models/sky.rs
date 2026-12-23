//! Inseln in der Luft: runder Grasdeckel, darunter hängender Fels.
use super::{mesh::vert, parts::tube, solid::cube};
use glam::{Vec2, Vec3};
use skald_asset::{
    RawMesh,
    make::{fbm, fbm3, rnd, st},
};

/// Insel mit den halben Ausmaßen `wide`, Oberkante bei 0, überall begehbar eben. `deep`: wie weit der Fels hängt
pub fn island(seed: u32, wide: Vec2, deep: f32) -> RawMesh {
    let mut m = RawMesh::default();
    // Rand: abgerundetes Rechteck mit Buchten
    let edge = move |a: f32| {
        let (s, c) = a.sin_cos();
        let q = (c.abs().powf(4.0) + s.abs().powf(4.0)).powf(-0.25);
        let bay = 1.0 + 0.05 * fbm(c * 1.7 + seed as f32, s * 1.7, 3, seed);
        Vec2::new(c, s) * q * bay
    };
    cube(&mut m, "cliff", 40, |c| {
        let flat = Vec2::new(c.x, c.z);
        let r = flat.abs().max_element().max(1e-4);
        let e = edge(flat.y.atan2(flat.x));
        // Oben eben, unten ein Trichter aus Zacken
        let down = (1.0 - c.y) * 0.5;
        let shrink = if c.y > 0.999 { 1.0 } else { 1.0 - 0.72 * down.powf(1.5) };
        let ledge = 1.0 + 0.10 * (down * 17.0 + 2.0 * fbm3(c * 2.0, 2, seed)).sin() * st(0.05, 0.3, down);
        let xz = e * r * wide * shrink * ledge;
        let hang = deep * (1.0 - r * r * 0.75) * st(0.55, 1.0, down) + down * (0.9 + 0.25 * deep);
        // Der Fels liegt eine Handbreit unter dem Rasen, sonst sticht er auf groben Stufen hindurch
        let at = Vec3::new(xz.x, -0.07 - hang, xz.y);
        let (a, b) = (fbm3(at * 0.9 + seed as f32 * 3.1, 4, seed), fbm3(at * 3.3, 4, seed + 2));
        let k = st(0.0, 0.10, down);
        let p = at + Vec3::new(a * 0.42 + b * 0.12, (0.30 * a + 0.10 * b) * k, a * -0.38 + b * 0.12) * k;
        let moss = st(0.30, 0.02, down + 0.12 * b);
        vert(p, Vec3::Y, [0.72 + 0.28 * st(-0.4, 0.2, b), 0.0, 0.5 + 0.4 * a, moss])
    });
    lawn(&mut m, seed, wide, &edge);
    m
}
/// Rasendeckel mit überhängendem Rand
fn lawn(m: &mut RawMesh, seed: u32, wide: Vec2, edge: &(impl Fn(f32) -> Vec2 + Sync)) {
    use std::f32::consts::TAU;
    let from = super::mesh::grid(m, "turf", 160, 26, true, |u, t| {
        let a = u * TAU;
        let e = edge(a);
        let lip = 0.22 + 0.16 * fbm(a.cos() * 5.0, a.sin() * 5.0, 3, seed + 5) + 0.07 * (a * 37.0).sin();
        // Von der Mitte nach außen, dann über die Kante hinunter
        let (r, y) = if t < 0.7 {
            let q = t / 0.7;
            (q, 0.012 + 0.03 * (1.0 - q))
        } else {
            let q = (t - 0.7) / 0.3;
            (1.0 + 0.035 * (q * std::f32::consts::PI).sin(), 0.012 - q * q * lip)
        };
        let xz = e * r * wide + Vec2::new(a.cos(), a.sin()) * 0.05 * (r - 0.9).max(0.0) * 10.0;
        let bare = st(0.40, 0.62, fbm(xz.x * 0.8 + 7.0, xz.y * 0.8, 4, seed + 8)) * st(1.0, 0.8, r);
        vert(Vec3::new(xz.x, y, xz.y), Vec3::Y, [1.0, 0.0, 0.5, bare])
    });
    super::mesh::close(m, from);
}
/// Pilz, von dem man hochspringt. Hutoberkante bei 0,62
pub fn mushroom() -> RawMesh {
    use super::solid::lathe;
    let mut m = RawMesh::default();
    lathe(&mut m, "stem", 40, 24, 3, |a, t| {
        let r = 0.16 + 0.10 * (1.0 - t).powi(3) + 0.012 * (a * 7.0).sin() * (1.0 - t);
        (r, t * 0.42)
    });
    lathe(&mut m, "cap", 72, 48, 4, |_, t| {
        // Unten von der Mitte nach außen, dann über die Wölbung zurück
        if t < 0.3 {
            let q = t / 0.3;
            (0.70 * q, 0.34 + 0.05 * (1.0 - q))
        } else {
            let q = (t - 0.3) / 0.7 * std::f32::consts::FRAC_PI_2;
            (0.72 * q.cos().max(0.0).powf(0.8), 0.34 + 0.28 * q.sin())
        }
    });
    for k in 0..11 {
        let (a, d) = (k as f32 * 2.399, 0.16 + 0.42 * (k as f32 / 11.0).sqrt());
        let y = 0.34 + 0.28 * (1.0 - (d / 0.72).powi(2)).max(0.0).sqrt();
        let at = Vec3::new(a.cos() * d, y, a.sin() * d);
        let n = Vec3::new(at.x, 0.55, at.z).normalize();
        let r = 0.045 + 0.035 * rnd(k, 0, 5);
        tube(&mut m, "dots", at - n * 0.02, at + n * 0.012, r, r * 0.8, 18);
    }
    m
}
/// Rollende Klette: Kugel mit Stacheln, Halbmesser 0,42 samt Spitzen, Mitte bei 0
pub fn burr() -> RawMesh {
    let mut m = RawMesh::default();
    let from = super::mesh::grid(&mut m, "burr", 48, 28, true, |u, t| {
        let ((s, c), (b, a)) = ((u * std::f32::consts::TAU).sin_cos(), (t * std::f32::consts::PI).sin_cos());
        let n = Vec3::new(c * b, a, s * b);
        vert(n * (0.29 + 0.012 * fbm3(n * 5.0, 3, 4)), n, [1.0, 0.0, 0.5, 0.0])
    });
    super::mesh::close(&mut m, from);
    for k in 0..46 {
        let y = 1.0 - (k as f32 + 0.5) / 23.0;
        let (s, c) = (k as f32 * 2.399_963).sin_cos();
        let n = Vec3::new(c * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt());
        tube(&mut m, "spike", n * 0.27, n * 0.42, 0.035, 0.002, 12);
    }
    m
}
/// Fahne am Mast, 3,2 m. Das Tuch weht mit `wind = true`
pub fn flag() -> RawMesh {
    let mut m = RawMesh::default();
    tube(&mut m, "pole", Vec3::ZERO, Vec3::Y * 3.2, 0.045, 0.032, 18);
    tube(&mut m, "gold", Vec3::Y * 3.18, Vec3::Y * 3.30, 0.075, 0.03, 18);
    super::mesh::grid(&mut m, "flag", 30, 18, false, |u, v| {
        let y = 3.08 - v * (0.95 - 0.12 * u);
        let z = 0.10 * (u * 7.0 + v).sin() * u;
        vert(Vec3::new(0.04 + u * 1.45, y, z), Vec3::Z, [1.0, 0.0, 0.5, 0.35 * u * u])
    });
    m
}
