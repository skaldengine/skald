//! Gebaute Grundkörper: Kasten, Rohr, Kegel, Ring. Alle mit gebrochenen Kanten, damit Licht daran hängen bleibt.
use super::mesh::{close, grid, vert};
use glam::{Mat3, Vec3};
use skald_asset::{RawMesh, make::rnd, unpack_normal};
use std::f32::consts::TAU;

/// Kasten um `at` mit halben Kanten `half`. In den Farben: b = Zufall je Kasten, a = blanke Kanten für Lage b
pub fn slab(m: &mut RawMesh, mat: &str, at: Vec3, half: Vec3, round: f32) {
    turned(m, mat, at, half, round, Mat3::IDENTITY);
}
/// Derselbe Kasten, um seine Mitte gedreht
pub fn turned(m: &mut RawMesh, mat: &str, at: Vec3, half: Vec3, round: f32, turn: Mat3) {
    let from = m.vertices.len();
    let tone = rnd((at.x * 97.0) as i32 + (at.z * 31.0) as i32, (at.y * 53.0) as i32 + from as i32, 7);
    let r = round.min(half.min_element() * 0.98);
    for k in 0..6 {
        let (a, s) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        let (b, c) = ((a + 1) % 3, (a + 2) % 3);
        // Zwei Streifen Rundung an jeder Kante, dazwischen eine Fläche
        let line = |t: f32, h: f32| match (t * 5.0).round() as i32 {
            0 => -h,
            1 => -h + r * 0.35,
            2 => -h + r,
            3 => h - r,
            4 => h - r * 0.35,
            _ => h,
        };
        grid(m, mat, 5, 5, false, |u, v| {
            let mut p = Vec3::ZERO;
            (p[a], p[b], p[c]) = (half[a] * s, line(u, half[b]) * s, line(v, half[c]));
            let q = p.clamp(-(half - r), half - r);
            let d = (p - q).normalize_or(Vec3::Y);
            let edge = if d.abs().max_element() < 0.98 { 1.0 } else { 0.0 };
            vert(at + turn * (q + d * r), turn * d, [1.0, 0.0, tone, edge])
        });
    }
    wind(m, from);
}
/// Rohr oder Kegel von `a` nach `b` mit den Halbmessern `ra`, `rb`, an beiden Enden geschlossen
pub fn tube(m: &mut RawMesh, mat: &str, a: Vec3, b: Vec3, ra: f32, rb: f32, n: usize) {
    let axis = (b - a).normalize();
    let side = axis.cross(if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
    let up = axis.cross(side);
    let long = a.distance(b);
    let bev = (ra.max(rb) * 0.12).min(long * 0.2).min(0.03);
    let rows = [(0.0, 0.0), (ra - bev, 0.0), (ra, bev), (rb, long - bev), (rb - bev, long), (0.0, long)];
    let tone = rnd((a.x * 91.0) as i32, (a.z * 47.0 + a.y * 13.0) as i32, 9);
    let from = m.vertices.len();
    for w in rows.windows(2) {
        // Jeder Streifen hat seine eigene Neigung, so bleiben die Kanten scharf
        let (out, along) = (w[1].1 - w[0].1, w[0].0 - w[1].0);
        grid(m, mat, n, 1, true, |u, t| {
            let ((s, c), (r, y)) = ((u * TAU).sin_cos(), w[(t > 0.5) as usize]);
            let ray = side * c + up * s;
            let nrm = (ray * out + axis * along).normalize_or(axis);
            vert(a + axis * y + ray * r.max(0.0), nrm, [1.0, 0.0, tone, 0.0])
        });
    }
    wind(m, from);
}
/// Ring um `at` in der Ebene quer zu `axis`
pub fn ring(m: &mut RawMesh, mat: &str, at: Vec3, axis: Vec3, big: f32, thin: f32, n: usize) {
    let axis = axis.normalize();
    let side = axis.cross(if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
    let up = axis.cross(side);
    let from = grid(m, mat, n, 14, true, |u, t| {
        let ((s, c), (b, a)) = ((u * TAU).sin_cos(), (t * TAU).sin_cos());
        let out = side * c + up * s;
        vert(at + out * (big + thin * a) + axis * thin * b, out * a + axis * b, [1.0, 0.0, 0.5, 0.0])
    });
    close(m, from);
}
/// Dreiecke ab Ecke `from` so drehen, dass ihre Vorderseite dorthin zeigt, wohin die Normalen zeigen
pub fn wind(m: &mut RawMesh, from: usize) {
    let v = &m.vertices;
    let wrong = |t: &[u32]| {
        let p = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].pos));
        let n: Vec3 = t.iter().map(|i| unpack_normal(v[*i as usize].normal)).sum();
        (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0
    };
    m.indices.chunks_exact_mut(3).filter(|t| t[0] as usize >= from && wrong(t)).for_each(|t| t.swap(1, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Geschlossene Körper: Ihr Rauminhalt stimmt nur, wenn alle Dreiecke nach außen zeigen
    #[test]
    fn solids_face_outward() {
        let volume = |m: &RawMesh| {
            let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
            m.indices.chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum::<f32>() / 6.0
        };
        let mut m = RawMesh::default();
        slab(&mut m, "a", Vec3::new(3.0, 1.0, -2.0), Vec3::new(0.5, 1.0, 1.5), 0.02);
        assert!((volume(&m) - 6.0).abs() < 0.05, "{}", volume(&m));
        let mut m = RawMesh::default();
        tube(&mut m, "a", Vec3::Y, Vec3::Y * 3.0, 0.5, 0.5, 64);
        assert!((volume(&m) - 1.57).abs() < 0.03, "{}", volume(&m));
    }
}
