//! Tangenten für Netze, die keine mitbringen.
use glam::{Vec2, Vec3};
use skald_asset::{Skin, Vertex, pack_tangent, unpack_normal};

/// Tangenten aus den UV. Gespiegelte Hälften bekommen eigene Ecken, sonst heben sie sich an der Naht auf.
pub fn tangents(v: &mut Vec<Vertex>, skin: &mut Vec<Skin>, source: &mut Vec<u32>, idx: &mut [u32]) {
    let n = v.len();
    let mut twin = vec![[u32::MAX; 2]; n];
    let mut sum: Vec<[Vec3; 2]> = vec![[Vec3::ZERO; 2]; n];
    for t in idx.chunks_exact_mut(3) {
        let c = [0, 1, 2].map(|k| v[t[k] as usize]);
        let (p, w) = (c.map(|c| Vec3::from(c.pos)), c.map(|c| Vec2::from(c.uv)));
        let (e1, e2, d1, d2) = (p[1] - p[0], p[2] - p[0], w[1] - w[0], w[2] - w[0]);
        let det = d1.perp_dot(d2);
        let side = (det < 0.0) as usize;
        let area = e1.cross(e2).length();
        let (a, b) = if det.abs() > 1e-16 {
            ((e1 * d2.y - e2 * d1.y) / det, (e2 * d1.x - e1 * d2.x) / det)
        } else {
            (Vec3::ZERO, Vec3::ZERO)
        };
        for i in t {
            let k = &mut twin[*i as usize];
            if k[side] == u32::MAX {
                if k[1 - side] == u32::MAX {
                    k[side] = *i;
                } else {
                    k[side] = v.len() as u32;
                    v.push(v[*i as usize]);
                    source.push(source[*i as usize]);
                    sum.push([Vec3::ZERO; 2]);
                    if !skin.is_empty() {
                        skin.push(skin[*i as usize]);
                    }
                }
            }
            *i = k[side];
            sum[*i as usize][0] += a.normalize_or_zero() * area;
            sum[*i as usize][1] += b.normalize_or_zero() * area;
        }
    }
    for (v, [a, b]) in v.iter_mut().zip(sum) {
        let n = unpack_normal(v.normal);
        let t = (a - n * n.dot(a)).try_normalize().unwrap_or_else(|| n.any_orthonormal_vector());
        v.tangent = pack_tangent(t, n.cross(t).dot(b));
    }
}
