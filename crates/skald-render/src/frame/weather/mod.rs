mod clouds;
mod data;
mod luts;
mod plain;
mod rain;
mod roof;
mod stars;

use super::{Ctx, instances::Scene};
use crate::{AIR_CLOUDS, AIR_SKY, AIR_WEATHER, AirView, Instance, Soil, View, res::Resources};
use anyhow::Result;
use glam::Vec2;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipelines, vk};
use std::sync::Arc;

pub struct Weather {
    luts: luts::Luts,
    clouds: clouds::Clouds,
    roof: roof::Roof,
    rain: rain::Rain,
    stars: stars::Stars,
    soil: Option<(Arc<Soil>, Image)>,
    pub fine: f32,
}
impl Weather {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            luts: luts::Luts::new(pl),
            clouds: clouds::Clouds::new(pl),
            roof: roof::Roof::new(pl),
            rain: rain::Rain::new(pl),
            stars: stars::Stars::new(pl),
            soil: None,
            fine: 1.0,
        }
    }

    pub fn prepare(&mut self, gpu: &Arc<Gpu>, a: &AirView, sight: Option<[u32; 2]>) -> Result<()> {
        if a.gpu.on & AIR_SKY != 0 {
            self.luts.prepare(gpu, sight.is_some())?;
            self.stars.prepare(gpu)?;
        }
        if a.gpu.on & AIR_CLOUDS != 0 {
            self.clouds.prepare(gpu, sight)?;
        }
        if a.shelter && sight.is_some() {
            self.roof.prepare(gpu)?;
        }
        if let Some(s) = a.soil.as_ref().filter(|s| self.soil.as_ref().is_none_or(|o| !Arc::ptr_eq(&o.0, s))) {
            let img = gpu.image(&ImageDesc::d2("soil", vk::Format::R32G32_SFLOAT, s.n, s.n))?;
            gpu.fill_image(&img, bytemuck::cast_slice(&s.cells), &[0])?;
            if let Some(old) = self.soil.replace((s.clone(), img)) {
                gpu.destroy_image(old.1);
            }
        }
        Ok(())
    }
    pub fn shift(&mut self, by: Vec2) {
        self.roof.shift(by);
    }

    pub fn before(&mut self, cmd: &mut Cmd, x: &Ctx) {
        let on = x.v.air.gpu.on;
        if on & AIR_SKY != 0 {
            cmd.scope("air", |cmd| self.luts.record(cmd, x, luts::EXACT));
        }
        if on & AIR_CLOUDS != 0 {
            cmd.scope("cloud maps", |cmd| self.clouds.maps(cmd, x));
        }
    }
    pub fn ambient(&self, cmd: &Cmd, x: &Ctx) {
        if x.v.air.gpu.on & (AIR_SKY | AIR_CLOUDS) != 0 {
            self.luts.ambient(cmd, x);
        }
    }
    pub fn falls(v: &View, things: &[Instance]) -> bool {
        let a = &v.air.gpu;
        let weather =
            a.rain.max(a.snow).max(a.hail) > 0.0 || a.wet.max(a.pool).max(a.snow_depth) > 0.0 || a.drip > 0.01;
        let snowy = || things.iter().any(|i| i.snow > 0.0) || v.fields.iter().any(|f| f.looks.snow > 0.0);
        weather || snowy()
    }
    pub fn needs_roof(&mut self, v: &View, things: &[Instance]) -> bool {
        let on = v.air.shelter && (!self.roof.filled || Self::falls(v, things));
        if !on {
            self.roof.rest();
        }
        on
    }
    pub fn shelter(&mut self, cmd: &mut Cmd, x: &Ctx, res: &Resources, s: &Scene) {
        cmd.scope("shelter", |cmd| self.roof.record(cmd, x, res, s));
    }
    pub fn view(&mut self, cmd: &mut Cmd, x: &Ctx) {
        let on = x.v.air.gpu.on;
        if on & AIR_CLOUDS != 0 {
            cmd.scope("clouds", |cmd| self.clouds.view(cmd, x, self.fine));
        }
        if on & AIR_SKY != 0 {
            cmd.scope("far air", |cmd| self.luts.far(cmd, x));
        }
    }
    pub fn stars(&self, cmd: &mut Cmd, x: &Ctx) {
        if x.v.air.gpu.on & AIR_SKY != 0 && x.v.air.gpu.stars > 0.001 {
            cmd.scope("stars", |cmd| self.stars.record(cmd, x));
        }
    }
    pub fn draw_fall(&self, cmd: &Cmd, x: &Ctx, pane: u32) {
        if x.v.air.gpu.on & AIR_WEATHER != 0 {
            self.rain.draw(cmd, x, self.fine.min(1.5), pane);
        }
    }
}
