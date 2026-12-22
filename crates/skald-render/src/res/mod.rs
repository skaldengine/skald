//! Alles, was auf der Grafikkarte liegt: Netze, Texturen, Materialien.
mod commit;
mod desc;
mod material;
mod mesh;
mod skinned;
mod texture;

pub use desc::{LayerDesc, MaterialDesc};
pub use mesh::GpuMesh;
pub use skinned::{POOL, Skinned};
pub use texture::TexSet;

use crate::gpu_types::MaterialGpu;
use skald_gpu::{Buffer, Gpu, Image};
use std::{collections::HashMap, sync::Arc};

pub struct Resources {
    pub gpu: Arc<Gpu>,
    pub meshes: Vec<GpuMesh>,
    pub mesh_ids: HashMap<String, u32>,
    pub sets: HashMap<String, TexSet>,
    pub images: Vec<Image>,
    pub materials: Vec<MaterialGpu>,
    pub material_ids: HashMap<String, u32>,
    pub skinned: Vec<Skinned>,
    pub pool: Option<Buffer>,
    pub mesh_buf: Option<Buffer>,
    pub material_buf: Option<Buffer>,
    dirty: bool,
    /// Nicht alle Textursätze sind da, weil das Spiel szenenweise lädt
    pub partial: bool,
    /// Plätze entladener Netze, die das nächste bekommt
    holes: Vec<u32>,
}

impl Resources {
    pub fn new(gpu: &Arc<Gpu>) -> Self {
        Self {
            gpu: gpu.clone(),
            meshes: vec![],
            mesh_ids: HashMap::new(),
            sets: HashMap::new(),
            images: vec![],
            materials: vec![],
            material_ids: HashMap::new(),
            skinned: vec![],
            pool: None,
            mesh_buf: None,
            material_buf: None,
            dirty: true,
            partial: false,
            holes: vec![],
        }
    }
}
