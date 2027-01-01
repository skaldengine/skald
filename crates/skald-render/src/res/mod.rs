mod art;
mod burn;
mod clear;
mod commit;
mod decal;
mod desc;
mod fabric;
mod face;
mod flags;
mod glass;
mod groom;
mod keys;
mod leaf;
mod material;
mod mesh;
mod once;
mod own;
mod pack;
mod paint;
mod rich;
mod sheet;
mod skin;
mod skinned;
mod stack;
mod stream;
mod texture;
mod turf;
mod whole;

pub use art::{Art, Levels};
pub use burn::BurnDesc;
pub(crate) use clear::Clear;
pub use decal::DecalDesc;
pub use desc::{LayerDesc, MaterialDesc};
pub use fabric::{FabricDesc, Weave};
pub use face::{Face, FaceLook};
pub use flags::fits;
pub use glass::{GlassDesc, VeilDesc};
pub(crate) use glass::{PANE, SOLID};
pub use groom::{Channel, GroomDesc, SpotDesc};
pub(crate) use leaf::Leaf;
pub use mesh::{GpuMesh, Names};
pub(crate) use once::{Once, any, painted};
pub use paint::PaintDesc;
pub(crate) use rich::{is_bare, needs as is_rich};
pub use sheet::Sheet;
pub use skald_asset::{Reach, Spot};
pub use skin::SkinDesc;
pub use skinned::Skinned;
pub use stack::{By, MOST_LAYERS, StackDesc, TermDesc};
pub use stream::StreamStats;
pub(crate) use stream::rays;
pub use texture::{SetImages, TexSet};

use crate::{VolumeTex, gpu_types::MaterialGpu};
use anyhow::Result;
use skald_gpu::{Buffer, Gpu, Image, Loader};
use std::{collections::HashMap, sync::Arc};

pub struct Resources {
    pub gpu: Arc<Gpu>,
    pub meshes: Vec<GpuMesh>,
    pub mesh_ids: HashMap<String, u32>,
    pub sets: HashMap<String, TexSet>,
    dots: HashMap<String, leaf::Dots>,
    seen: leaf::Seen,
    smooth: Option<TexSet>,
    pub images: Vec<Image>,
    pub materials: Vec<MaterialGpu>,
    pub material_ids: HashMap<String, u32>,
    pub(crate) rich: bool,
    pub(crate) own_rich: bool,
    pub(crate) fine: bool,
    pub(crate) mirrors: bool,
    grooms: usize,
    wearers: rich::Rich,
    pub skinned: Vec<Skinned>,
    pub pool: Option<Buffer>,
    pub mesh_buf: Option<Buffer>,
    pub material_buf: Option<Buffer>,
    dirty: bool,
    edition: u32,
    rows: Vec<u32>,
    new_materials: bool,
    looks: u32,
    descs: Vec<(String, MaterialDesc)>,
    more: Vec<(String, MaterialDesc)>,
    pub partial: bool,
    pub(crate) exact_leaves: bool,
    pub(crate) own_whole: bool,
    pub volumes: HashMap<String, VolumeTex>,
    holes: Vec<u32>,
    moves: u64,
    loader: Option<Loader>,
    pub(crate) stream: stream::Stream,
    pub own: crate::own::Stock,
}

impl Resources {
    pub fn new(gpu: &Arc<Gpu>) -> Result<Self> {
        Ok(Self {
            gpu: gpu.clone(),
            meshes: vec![],
            mesh_ids: HashMap::new(),
            sets: HashMap::new(),
            dots: HashMap::new(),
            seen: Default::default(),
            smooth: None,
            images: vec![],
            materials: vec![],
            material_ids: HashMap::new(),
            rich: false,
            own_rich: false,
            fine: false,
            mirrors: false,
            grooms: 0,
            wearers: Default::default(),
            skinned: vec![],
            pool: None,
            mesh_buf: None,
            material_buf: None,
            dirty: true,
            edition: 0,
            rows: vec![],
            new_materials: true,
            looks: 0,
            descs: vec![],
            more: vec![],
            partial: false,
            exact_leaves: false,
            own_whole: false,
            volumes: HashMap::new(),
            holes: vec![],
            moves: 0,
            loader: None,
            stream: stream::Stream::new(gpu)?,
            own: Default::default(),
        })
    }
    pub fn moves(&self) -> u64 {
        self.moves
    }
}
