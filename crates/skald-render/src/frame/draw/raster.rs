use super::With;
use crate::frame::{Common, Ctx, figures, raster::Raster};
use anyhow::Result;
use skald_gpu::Cmd;

impl Raster {
    pub(super) fn draw(&mut self, cmd: &mut Cmd, x: &Ctx, p: &mut Common, w: &mut With) -> Result<()> {
        self.sky(cmd, x, &p.sky.img);
        cmd.scope("characters", |cmd| p.figures.record(cmd, x, w.res, w.skins));
        figures::settle(w.res, w.skins, x.v.part.is_some_and(|p| p.more));
        let asked = self.shadows(cmd, x, w.task, w.now)?;
        self.geometry(cmd, x, w.task, (w.now, asked));
        cmd.clear(&x.t.mask);
        self.lamps(cmd, x, &mut p.lamps);
        self.shade(cmd, x)
    }
}
