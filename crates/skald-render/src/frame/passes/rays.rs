use crate::frame::*;
use anyhow::Result;
use skald_gpu::{Gpu, Pipelines};

pub struct RayPasses {
    pub(crate) geometry: geometry::Geometry,
    pub(crate) hair: hair::Hair,
    pub(crate) indirect: indirect::Indirect,
    pub(crate) lighting: lighting::Lighting,
    pub(crate) far_mirror: far_mirror::FarMirror,
    pub(crate) denoise: denoise::Denoise,
    pub(crate) reference: reference::Reference,
    pub(crate) skin: skin::Skin,
    pub(crate) composite: composite::Composite,
    pub(crate) contact: contact::Contact,
    pub(crate) bend: bend::Bend,
    pub(crate) world: world::World,
}
impl RayPasses {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines, geometry: geometry::Geometry) -> Result<Self> {
        Ok(Self {
            geometry,
            hair: hair::Hair::new(pl),
            indirect: indirect::Indirect::new(pl),
            lighting: lighting::Lighting::new(pl),
            far_mirror: far_mirror::FarMirror::new(pl),
            denoise: denoise::Denoise::new(pl),
            reference: reference::Reference::new(pl),
            skin: skin::Skin::new(pl),
            composite: composite::Composite::new(pl),
            contact: contact::Contact::new(pl),
            bend: bend::Bend::new(pl),
            world: world::World::new(gpu)?,
        })
    }
}
