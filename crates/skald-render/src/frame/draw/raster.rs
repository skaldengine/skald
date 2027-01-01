use super::With;
use crate::{
    AIR_CLOUDS, AIR_SKY,
    frame::{Common, Ctx, figures, raster::Raster},
};
use anyhow::Result;
use skald_gpu::Cmd;

const SKY_EVERY: u64 = 4;

impl Raster {
    pub(super) fn draw(&mut self, cmd: &mut Cmd, x: &Ctx, p: &mut Common, w: &mut With) -> Result<()> {
        cmd.scope("tracks+sky", |cmd| self.above(cmd, x, p, w));
        cmd.scope("characters", |cmd| p.figures.record(cmd, x, w.res, w.skins));
        figures::settle(w.res, w.skins, w.more);
        let asked = self.shadows(cmd, x, w.task, w.now)?;
        let asks = (&self.lists.work, w.task.depth, asked);
        let asked = self.far.drawer.record(w.gpu, cmd, x, w.portraits, asks)?;
        self.woods(cmd, x, w.task.far.at)?;
        self.geometry(cmd, x, w.task, (w.now, asked));
        cmd.clear(&x.t.mask);
        p.weather.far(cmd, x);
        cmd.scope("fog", |cmd| self.fog.record(cmd, x));
        self.near(w.gpu, cmd, x)?;
        self.lamps(cmd, x, &mut p.lamps);
        self.shade(cmd, x, w.quality, w.task.far.at)?;
        if let Some((stars, n)) = p.weather.night(x) {
            self.stars(cmd, x, stars, n);
        }
        self.water(w.gpu, cmd, x, w.quality)?;
        self.fall(cmd, x, w.quality.weather);
        w.fx.record(cmd, x, &p.water, (&w.res.meshes, w.quality.smoke, w.live))?;
        p.volumes.record(cmd, x, &w.res.volumes)?;
        self.veils(cmd, x, (&p.volumes, &*w.fx), (&p.lamps, w.quality.fog));
        p.haze.record(cmd, x, w.fx, &p.glass, false)?;
        Ok(())
    }
    fn above(&self, cmd: &mut Cmd, x: &Ctx, p: &mut Common, w: &With) {
        let on = x.v.air.gpu.on;
        p.weather.tables(cmd, x);
        if let Some(dark) = p.weather.dark().filter(|_| on & AIR_CLOUDS != 0 && !self.clouds.rests()) {
            cmd.scope("clouds", |cmd| self.clouds.record(cmd, x, dark, w.quality.weather));
        }
        let slow = on & (AIR_SKY | AIR_CLOUDS) != 0 && x.reset == 0 && !self.clouds.fresh();
        if !slow || w.n.is_multiple_of(SKY_EVERY) {
            self.sky(cmd, x, &p.sky.img);
        }
        p.weather.ambient(cmd, x);
    }
}
