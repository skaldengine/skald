//! Bausteine für alle Modelle: Ecke, Gitter, geschlossener Körper.
use glam::Vec3;
use rayon::prelude::*;
use skald_asset::{RawMesh, Vertex, pack_normal};

pub fn vert(pos: Vec3, n: Vec3, col: [f32; 4]) -> Vertex {
    Vertex {
        pos: pos.into(),
        normal: pack_normal(n),
        color: col.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8),
        ..Default::default()
    }
}
/// Gitter aus nu × nv Vierecken, vorne ist gegen den Uhrzeigersinn.
/// `round`: die letzte Spalte schließt an die erste an.
pub fn grid(
    m: &mut RawMesh,
    mat: &str,
    nu: usize,
    nv: usize,
    round: bool,
    f: impl Fn(f32, f32) -> Vertex + Sync,
) -> usize {
    let (from, w) = (m.vertices.len(), if round { nu } else { nu + 1 });
    let mat = m.material(mat);
    m.vertices.par_extend(
        (0..w * (nv + 1)).into_par_iter().map(|i| f((i % w) as f32 / nu as f32, (i / w) as f32 / nv as f32)),
    );
    for j in 0..nv {
        for i in 0..nu {
            let id = |a: usize, b: usize| (from + b * w + a % w) as u32;
            let q = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
            m.indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            m.tri_material.extend([mat; 2]);
        }
    }
    from
}
/// Geschlossenen Körper nach außen drehen und weich beleuchten
pub fn close(m: &mut RawMesh, from: usize) {
    let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
    let first = m.indices.chunks_exact(3).position(|t| t[0] as usize >= from).unwrap_or(0) * 3;
    let volume: f32 = m.indices[first..].chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum();
    if volume < 0.0 {
        m.indices[first..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }
    m.smooth(from);
}
