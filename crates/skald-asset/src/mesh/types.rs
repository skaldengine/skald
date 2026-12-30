use super::{MorphEntry, MorphInfo};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, PartialEq, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: u32,
    pub tangent: u32,
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Cluster {
    pub sphere: [f32; 4],
    pub cone: [i8; 4],
    pub vert_off: u32,
    pub tri_off: u32,
    pub counts: u32,
    pub lod_sphere: [f32; 4],
    pub parent_sphere: [f32; 4],
    pub lod_error: f32,
    pub parent_error: f32,
    pub grow: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Skin {
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub pos: Vec3,
    pub rot: Quat,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct Leaves {
    pub hides: [f32; 2],
    pub ao: f32,
    pub tone: f32,
    pub spots: Vec<[u16; 2]>,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct MeshInfo {
    pub version: u32,
    pub materials: Vec<String>,
    pub center: Vec3,
    pub radius: f32,
    pub min: Vec3,
    pub max: Vec3,
    pub bones: Vec<Bone>,
    pub source_tris: usize,
    pub rt_error: f32,
    #[serde(default)]
    pub cards: bool,
    #[serde(skip)]
    pub ground: bool,
    pub rt_far: u32,
    pub need: Vec<(f32, u32)>,
    #[serde(default)]
    pub cover: Vec<Leaves>,
    #[serde(default)]
    pub morph: Option<MorphInfo>,
}
impl MeshInfo {
    pub fn ground(center: Vec3, radius: f32, [min, max]: [Vec3; 2], rt_error: f32) -> Self {
        Self { center, radius, min, max, rt_error, ground: true, ..Self::default() }
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub info: MeshInfo,
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub clusters: Vec<Cluster>,
    pub cluster_verts: Vec<u32>,
    pub cluster_tris: Vec<u32>,
    pub rt_indices: Vec<u32>,
    pub rt_materials: Vec<u32>,
    pub cut: Vec<bool>,
    pub airy: Vec<bool>,
    pub leaves: Vec<bool>,
    pub extra: std::collections::BTreeMap<String, Vec<u8>>,
    pub morph_of: Vec<u32>,
    pub morphs: Vec<MorphEntry>,
}

impl Cluster {
    pub(super) fn in_cut(&self, error: f32) -> bool {
        self.lod_error <= error && self.parent_error > error
    }
    pub(super) fn verts(&self) -> usize {
        (self.counts & 0xff) as usize
    }
    pub(super) fn tris(&self) -> usize {
        (self.counts >> 8 & 0xff) as usize
    }
    pub(super) fn material(&self) -> u32 {
        self.counts >> 16
    }
    pub(super) fn pack_counts(verts: usize, tris: usize, material: u32) -> u32 {
        verts as u32 | (tris as u32) << 8 | material << 16
    }
}

impl Mesh {
    pub(super) fn corners(&self, c: &Cluster, tri: usize) -> [u32; 3] {
        let w = self.cluster_tris[c.tri_off as usize + tri];
        [0, 1, 2].map(|k| self.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize])
    }
    pub fn need(info: &MeshInfo, error: f32) -> u32 {
        info.need.iter().rev().find(|n| n.0 <= error).map_or(u32::MAX, |n| n.1)
    }
    pub fn far_error(info: &MeshInfo) -> f32 {
        let least = info.need.last().map_or(0, |n| n.1);
        info.need.iter().find(|n| n.1 == least).map_or(0.0, |n| n.0)
    }
    pub fn inverse_bind(&self) -> Vec<Mat4> {
        let mut w: Vec<Mat4> = vec![];
        for b in &self.info.bones {
            let l = Mat4::from_rotation_translation(b.rot, b.pos);
            w.push(if b.parent < 0 { l } else { w[b.parent as usize] * l });
        }
        w.iter().map(|m| m.inverse()).collect()
    }
}
