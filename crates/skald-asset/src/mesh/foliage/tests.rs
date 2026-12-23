//! Rechnet nach, was shaders/cluster_grow.slang am Ende des Wegs zeichnet: Es muss die gröbere Stufe sein.
use super::super::{Cluster, GROW_BLADES, GROW_CARDS, Mesh, RawMesh, Vertex, pack_normal, unpack_normal};
use glam::Vec3;

/// Viele kleine Rechtecke, durcheinander gedreht. `sides`: 4 = Blatt, 3 = Halm
fn leaves(sides: usize) -> Mesh {
    let mut m = RawMesh { materials: vec!["leaf".into()], ..Default::default() };
    let mut s = 7u32;
    let mut rnd = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..900 {
        let o = Vec3::new(rnd(), rnd(), rnd()) * 3.0;
        let long = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize_or(Vec3::Y);
        let wide = long.any_orthonormal_vector() * (0.01 + rnd() * 0.03);
        let long = long * (0.1 + rnd() * 0.1);
        let n = m.vertices.len() as u32;
        let corners = [
            (o - wide, [0.0, 0.0]),
            (o + wide, [1.0, 0.0]),
            (o + wide + long, [1.0, 1.0]),
            (o - wide + long, [0.0, 1.0]),
        ];
        for (p, uv) in corners.into_iter().take(sides) {
            m.vertices.push(Vertex {
                pos: p.into(),
                normal: pack_normal(Vec3::Y),
                uv,
                color: [200; 4],
                ..Default::default()
            });
        }
        m.indices.extend([n, n + 1, n + 2]);
        m.tri_material.push(0);
        if sides == 4 {
            m.indices.extend([n, n + 2, n + 3]);
            m.tri_material.push(0);
        }
    }
    let cut = if sides == 4 { vec!["leaf".to_string()] } else { vec![] };
    m.cook(&cut, &[]).unwrap()
}

fn corners(m: &Mesh, c: &Cluster) -> Vec<Vec3> {
    m.cluster_verts[c.vert_off as usize..][..c.verts()].iter().map(|k| m.vertices[*k as usize].pos.into()).collect()
}

/// Ecken eines Halms am Ende des Wegs, nichts, wenn er verschwindet
fn grown(p: &[Vec3], grow: u32, me: usize) -> Option<Vec<Vec3>> {
    let card = grow & GROW_CARDS != 0;
    let per = if card { 4 } else { 3 };
    if grow >> me & 1 != 0 {
        return None;
    }
    let of = |k: usize| p.get(k * per..(k + 1) * per);
    let a = of(me).unwrap();
    let Some(b) = of(me ^ 1) else { return Some(a.to_vec()) };
    let root = |q: &[Vec3]| (q[0] + q[1]) * 0.5;
    let (wide, wide2) = (a[0].distance(a[1]), b[0].distance(b[1]));
    if card {
        let more = (wide2 * b[1].distance(b[2]) / (wide * a[1].distance(a[2]))).min(1.6);
        let mid = (a[0] + a[2]) * 0.5;
        return Some(a.iter().map(|q| mid + (*q - mid) * (1.0 + more).sqrt()).collect());
    }
    let (r, len) = (root(a), root(a).distance(a[2]));
    let w = wide + wide2 * root(b).distance(b[2]) / len;
    let s = (w / (len * 0.4)).sqrt().max(1.0);
    Some(vec![r + (a[0] - r) * (w / (s * wide)), r + (a[1] - r) * (w / (s * wide)), r + (a[2] - r) * s])
}

#[test]
fn growing_ends_at_the_next_level() {
    for sides in [3, 4] {
        let m = leaves(sides);
        assert!(m.vertices.iter().all(|v| unpack_normal(v.normal).is_finite()));
        let growing: Vec<_> = m.clusters.iter().filter(|c| c.grow & (GROW_BLADES | GROW_CARDS) != 0).collect();
        assert!(growing.len() > 10, "{} of {} clusters grow", growing.len(), m.clusters.len());
        for c in growing {
            assert_eq!(c.grow & GROW_CARDS != 0, sides == 4);
            assert_eq!(c.verts() % sides, 0);
            let mine = corners(&m, c);
            let next: Vec<Vec3> = m
                .clusters
                .iter()
                .filter(|p| p.lod_error == c.parent_error && p.lod_sphere == c.parent_sphere)
                .flat_map(|p| corners(&m, p))
                .collect();
            for me in 0..c.verts() / sides {
                let Some(q) = grown(&mine, c.grow, me) else { continue };
                let hull = Vec3::from_slice(&c.sphere[..3]);
                assert!(q.iter().all(|q| q.distance(hull) <= c.sphere[3] + 1e-3));
                let same = |p: &[Vec3]| p.iter().zip(&q).all(|(a, b)| a.distance(*b) < 1e-3);
                assert!(next.chunks_exact(sides).any(same), "blade {me} of {} does not meet its successor", c.verts());
            }
        }
    }
}
