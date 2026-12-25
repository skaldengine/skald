//! Alles, was auf der Grafikkarte liegt: Netze, Texturen, Materialien.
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

pub use art::{Art, Levels};
pub use burn::BurnDesc;
pub(crate) use clear::Clear;
pub use decal::DecalDesc;
pub use desc::{LayerDesc, MaterialDesc};
pub use fabric::{FabricDesc, Weave};
pub use face::{Face, FaceLook};
pub(crate) use glass::SOLID;
pub use glass::{GlassDesc, VeilDesc};
pub use groom::{Channel, GroomDesc, SpotDesc};
pub use mesh::{GpuMesh, Names};
pub(crate) use once::{Once, looks};
pub use paint::PaintDesc;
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
    /// Für Lagen ohne Textursatz: weiß, glatt, ganz Metall. Erst da, wenn ein Material ihn braucht
    smooth: Option<TexSet>,
    pub images: Vec<Image>,
    pub materials: Vec<MaterialGpu>,
    pub material_ids: HashMap<String, u32>,
    /// Ein Material des Spiels braucht den größeren Durchgang. Ob es zu sehen ist, sagt [`Self::is_rich`]
    pub(crate) rich: bool,
    pub(crate) own_rich: bool, // dasselbe für die mit einem Shader des Spiels
    /// So viele Materialien haben Haare aus `groom`
    grooms: usize,
    wearers: rich::Rich,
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
    /// Zählt jede Änderung an den Werten der Materialien
    looks: u32,
    descs: Vec<(String, MaterialDesc)>,
    /// Materialien der Fernsichten. Sie stehen in keiner Datei und kommen hinter die des Spiels
    more: Vec<(String, MaterialDesc)>,
    /// Nicht alle Textursätze sind da, weil das Spiel szenenweise lädt
    pub partial: bool,
    /// Bilderfolgen von Rauch und Brand aus `volumes/`
    pub volumes: HashMap<String, VolumeTex>,
    /// Plätze entladener Netze, die das nächste bekommt
    holes: Vec<u32>,
    /// Zählt, wie oft Netze kamen und gingen
    moves: u64,
    /// Für Netze ohne Hintergrund-Thread
    loader: Option<Loader>,
    /// Seiten und Strahlenteile, die kommen und gehen
    pub(crate) stream: stream::Stream,
    /// Shader des Spiels und welche Materialien sie benutzen
    pub own: crate::own::Stock,
}

impl Resources {
    pub fn new(gpu: &Arc<Gpu>) -> Result<Self> {
        Ok(Self {
            gpu: gpu.clone(),
            meshes: vec![],
            mesh_ids: HashMap::new(),
            sets: HashMap::new(),
            smooth: None,
            images: vec![],
            materials: vec![],
            material_ids: HashMap::new(),
            rich: false,
            own_rich: false,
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
            volumes: HashMap::new(),
            holes: vec![],
            moves: 0,
            loader: None,
            stream: stream::Stream::new(gpu)?,
            own: Default::default(),
        })
    }
    /// Ändert sich, sobald ein Netz kommt oder geht
    pub fn moves(&self) -> u64 {
        self.moves
    }
}
