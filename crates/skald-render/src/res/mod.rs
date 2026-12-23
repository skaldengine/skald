//! Alles, was auf der Grafikkarte liegt: Netze, Texturen, Materialien.
mod art;
mod commit;
mod desc;
mod face;
mod material;
mod mesh;
mod pack;
mod paint;
mod reach;
mod sheet;
mod skinned;
mod stack;
mod texture;

pub use art::{Art, Levels};
pub use desc::{LayerDesc, MaterialDesc};
pub use face::{Face, FaceLook};
pub use mesh::{GpuMesh, Names};
pub use paint::PaintDesc;
pub use reach::{Reach, Spot};
pub use sheet::Sheet;
pub use skinned::{POOL, Skinned};
pub use stack::{By, MOST_LAYERS, StackDesc, TermDesc};
pub use texture::{SetImages, TexSet};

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
    /// Ein Material hat Lack oder weitere Lagen: Dann läuft der größere Durchgang, siehe geometry_resolve.slang
    pub rich: bool,
    pub skinned: Vec<Skinned>,
    pub pool: Option<Buffer>,
    pub mesh_buf: Option<Buffer>,
    pub material_buf: Option<Buffer>,
    /// Etwas wurde ohne Hintergrund-Thread geladen, siehe [`Self::commit`]
    dirty: bool,
    /// Zählt jede Änderung an Nummern oder Schaltern der Materialien
    edition: u32,
    /// Geänderte Zeilen der Netztabelle
    rows: Vec<u32>,
    new_materials: bool,
    descs: Vec<(String, MaterialDesc)>,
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
            rich: false,
            skinned: vec![],
            pool: None,
            mesh_buf: None,
            material_buf: None,
            dirty: true,
            edition: 0,
            rows: vec![],
            new_materials: true,
            descs: vec![],
            partial: false,
            holes: vec![],
        }
    }
}
