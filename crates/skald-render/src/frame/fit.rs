use super::Passes;
use crate::{Look, Quality, View};
use anyhow::Result;
use glam::{Vec2, Vec3};
use skald_gpu::Gpu;
use std::sync::Arc;

pub struct Wish {
    pub quality: Quality,
    pub look: Look,
    pub out: [u32; 2],
}

impl Passes {
    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, r: &Wish, n: u64, live: bool) -> Result<()> {
        match &mut self.raster {
            Some(light) => light.fog.fit(gpu, r.quality.fog)?,
            None => self.fog.fit(gpu, r.quality.fog, n, live)?,
        }
        self.post.fit(gpu, v, r, live)
    }
    pub fn shift(&mut self, by: Vec3) {
        self.tracks.map.center += Vec2::new(by.x, by.z);
        self.water.shift(Vec2::new(by.x, by.z));
        self.glass.shift();
        self.weather.shift(Vec2::new(by.x, by.z));
        self.rays.iter_mut().for_each(|r| r.contact.shift());
        self.raster.iter_mut().for_each(|r| {
            r.shadows.forget();
            r.shadows.roofs.forget();
        });
        self.lamps.shift(by);
    }
}
