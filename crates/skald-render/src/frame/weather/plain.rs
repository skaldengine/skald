use super::{Ctx, Weather, luts::ROUGH};
use crate::{AIR_CLOUDS, AIR_SKY};
use skald_gpu::{Buffer, Cmd, Image};

impl Weather {
    pub fn tables(&mut self, cmd: &mut Cmd, x: &Ctx) {
        let on = x.v.air.gpu.on;
        if on & AIR_SKY != 0 {
            cmd.scope("air", |cmd| self.luts.record(cmd, x, ROUGH));
        }
        if on & AIR_CLOUDS != 0 {
            cmd.scope("cloud maps", |cmd| self.clouds.noise(cmd, x));
        }
    }
    pub fn dark(&self) -> Option<&Image> {
        self.clouds.maps.as_ref().map(|m| &m.shade)
    }
    pub fn far(&self, cmd: &mut Cmd, x: &Ctx) {
        if x.v.air.gpu.on & AIR_SKY != 0 {
            cmd.scope("far air", |cmd| self.luts.far(cmd, x));
        }
    }
    pub fn night(&self, x: &Ctx) -> Option<(&Buffer, u32)> {
        let a = &x.v.air.gpu;
        self.stars.list().filter(|_| a.on & AIR_SKY != 0 && a.stars > 0.001)
    }
}
