//! Vereinfachen über Texturnähte hinweg: Ein Dreieck, dessen Ecken auf verschiedenen Inseln der Textur liegen, zeigt
//! einen fremden, gestauchten Streifen davon.
use super::Vertex;
use glam::{Vec2, Vec3};

/// So viel mehr Textur je Meter als sonst gilt als gerissen
const TORN: f32 = 4.0;

/// Größe des größten Dreiecks in `to`, das über eine Naht gespannt ist, in Metern. `from`: woraus es entstand
pub(super) fn torn(from: &[u32], to: &[u32], verts: &[Vertex]) -> f32 {
    let side = |a: u32, b: u32| {
        let (a, b) = (&verts[a as usize], &verts[b as usize]);
        (Vec3::from(a.pos).distance(b.pos.into()), Vec2::from(a.uv).distance(b.uv.into()))
    };
    let sides = |t: &[u32]| [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
    let (long, uv) = from.chunks_exact(3).flat_map(sides).fold((0.0, 0.0), |s, e| (s.0 + e.0, s.1 + e.1));
    // Ohne UV gibt es keine Nähte
    let most = uv / f32::max(long, 1e-9) * TORN;
    if most <= 1e-6 {
        return 0.0;
    }
    let bad = |t: &[u32]| sides(t).iter().any(|(l, u)| *u > l * most + 1e-4);
    let size = |t: &[u32]| {
        let p = [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].pos));
        ((p[1] - p[0]).cross(p[2] - p[0]).length() * 0.5).sqrt()
    };
    to.chunks_exact(3).filter(|t| bad(t)).map(size).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_triangles_across_a_seam_count() {
        let v = |x: f32, z: f32, u: f32| Vertex { pos: [x, 0.0, z], uv: [u, z * 0.1], ..Default::default() };
        // Zwei Quadrate nebeneinander, das zweite liegt in der Textur weit weg
        let verts = [
            v(0.0, 0.0, 0.0),
            v(1.0, 0.0, 0.1),
            v(0.0, 1.0, 0.0),
            v(1.0, 1.0, 0.1),
            v(1.0, 0.0, 0.8),
            v(2.0, 0.0, 0.9),
            v(1.0, 1.0, 0.8),
            v(2.0, 1.0, 0.9),
        ];
        let from = [0, 2, 1, 1, 2, 3, 4, 6, 5, 5, 6, 7];
        assert_eq!(torn(&from, &from, &verts), 0.0);
        let across = torn(&from, &[0, 2, 5, 5, 2, 7], &verts);
        assert!((across - 1.0).abs() < 1e-5, "{across}");
    }
}
