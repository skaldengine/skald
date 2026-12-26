use super::folder;
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_asset::{Bone, Model, RawMesh, Skin, Vertex, pack_normal};
use std::f32::consts::{PI, TAU};

const ROUND: u32 = 24;
const HIGH: u32 = 16;

fn corner(x: u32, y: u32, size: f32) -> Vertex {
    let uv = [x as f32 / ROUND as f32, y as f32 / HIGH as f32];
    let (a, b) = (uv[0] * TAU, uv[1] * PI);
    let n = Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
    Vertex { pos: (n * size).to_array(), normal: pack_normal(n), tangent: 0, uv, color: [255, 255, 128, 0] }
}
pub(super) fn ball(material: &str, figure: bool) -> Result<Model> {
    round(material, (material, figure), 1.0)
}
pub(super) fn round(name: &str, (material, figure): (&str, bool), size: f32) -> Result<Model> {
    let vertices: Vec<_> = (0..=HIGH).flat_map(|y| (0..=ROUND).map(move |x| corner(x, y, size))).collect();
    let mut indices = vec![];
    for (x, y) in (0..HIGH).flat_map(|y| (0..ROUND).map(move |x| (x, y))) {
        let (a, b) = (y * (ROUND + 1) + x, (y + 1) * (ROUND + 1) + x);
        indices.extend([a, a + 1, b, b, a + 1, b + 1]);
    }
    let one = Skin { joints: [0; 4], weights: [255, 0, 0, 0] };
    let bone = Bone { name: "root".into(), parent: -1, pos: Vec3::ZERO, rot: Quat::IDENTITY };
    let raw = RawMesh {
        skin: if figure { vec![one; vertices.len()] } else { vec![] },
        bones: if figure { vec![bone] } else { vec![] },
        tri_material: vec![0; indices.len() / 3],
        materials: vec![material.into()],
        vertices,
        indices,
        ..Default::default()
    };
    std::fs::create_dir_all(folder())?;
    raw.cook(&[], &[])?.save(&folder().join(format!("{name}.skm")))
}
