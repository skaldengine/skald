use super::thick::{grass, levels, rail, sums};
use crate::mesh::{RawMesh, Vertex, holes::open_edges, pack_normal};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

fn lawn() -> RawMesh {
    let mut m = grass().0;
    for v in &mut m.vertices {
        let b = v.uv[0] as u32;
        v.pos[0] += (b * 7 % 20) as f32 * 0.018 - (b / 5 % 8) as f32 * 0.4;
        v.pos[2] += (b * 3 % 10) as f32 * 0.018 - (b / 40) as f32 * 0.4;
    }
    m
}

pub(super) fn rock() -> RawMesh {
    let mut m = RawMesh { materials: vec!["stone".into()], ..Default::default() };
    let (round, high) = (96u32, 48u32);
    let at = |i: u32, k: u32| {
        let (a, b) = ((i % round) as f32 / round as f32 * TAU, (k as f32 / high as f32 - 0.5) * PI);
        match k {
            0 => Vec3::NEG_Y,
            _ if k == high => Vec3::Y,
            _ => Vec3::new(b.cos() * a.cos(), b.sin(), b.cos() * a.sin()),
        }
    };
    for i in 0..=round {
        for k in 0..=high {
            let n = at(i, k);
            let bumps = 0.12 * (5.0 * n.x + 1.0).sin() * (4.0 * n.y).cos() + 0.05 * (13.0 * n.z + 9.0 * n.x).sin();
            let pos = (n * (1.0 + bumps)).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), ..Default::default() });
        }
    }
    for i in 0..round {
        for k in 0..high {
            let (a, b) = (i * (high + 1) + k, (i + 1) * (high + 1) + k);
            if k > 0 {
                m.indices.extend([a, a + 1, b]);
            }
            if k + 1 < high {
                m.indices.extend([b, a + 1, b + 1]);
            }
        }
    }
    m.tri_material = vec![0; m.indices.len() / 3];
    m
}

fn beam(m: &mut RawMesh, lo: Vec3, hi: Vec3) {
    for axis in 0..3 {
        for side in [lo, hi] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let i = m.vertices.len() as u32;
            let mut n = Vec3::ZERO;
            n[axis] = if side == hi { 1.0 } else { -1.0 };
            for (a, b) in [(lo, lo), (hi, lo), (hi, hi), (lo, hi)] {
                let mut p = side;
                (p[u], p[v]) = (a[u], b[v]);
                m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(n), ..Default::default() });
            }
            let turn = if side == hi { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
            m.indices.extend(turn.map(|k| i + k));
            m.tri_material.extend([0, 0]);
        }
    }
}

pub(super) fn fence() -> RawMesh {
    let mut m = RawMesh { materials: vec!["wood".into()], ..Default::default() };
    for k in 0..120 {
        let x = k as f32 * 0.12;
        beam(&mut m, Vec3::new(x, 0.0, 0.0), Vec3::new(x + 0.04, 1.2, 0.03));
    }
    for y in [0.2, 1.0] {
        beam(&mut m, Vec3::new(0.0, y, -0.03), Vec3::new(14.4, y + 0.06, 0.0));
    }
    m
}

#[test]
fn what_is_closed_or_thin_costs_no_triangle_more() {
    let open = |m: &RawMesh| {
        let vd = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.vertices), size_of::<Vertex>(), 0).unwrap();
        open_edges(&m.indices, &meshopt::generate_position_remap(&vd)).contains(&true)
    };
    for (name, m, edges) in [
        ("grass", grass().0, true),
        ("lawn", lawn(), true),
        ("rail", rail(), false),
        ("rock", rock(), false),
        ("fence", fence(), false),
    ] {
        assert_eq!(open(&m), edges, "{name}: does it have open edges?");
        let [before, now] = [false, true].map(|holes| sums(&levels(&m, true, holes)));
        assert!(before == now, "{name}: looking for holes changes triangles or errors");
    }
}
