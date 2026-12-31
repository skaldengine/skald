use super::{
    super::{Ctx, Targets, pipes::ids},
    Upscaler,
};
use anyhow::{Context, Result};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Own {
    pipe: Pipe,
}
impl Own {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("taa.slang", "taa") }
    }
}
impl Upscaler for Own {
    fn ready(&mut self, _: &Targets) -> Result<bool> {
        Ok(true)
    }
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> Result<()> {
        let (t, hdr, new, old) = (x.t, &x.t.hdr[x.cur], &x.t.full.taa[x.cur], &x.t.full.taa[x.old]);
        let (lock, held) = (&t.full.lock[x.cur], &t.full.lock[x.old]);
        let drift = &t.rays.as_ref().context("this upscaler needs the images for rays")?.drift;
        cmd.sampled(&[hdr, old, held, &t.motion, drift, &t.mask]).storage(&[new, lock]);
        let [depth, was] = [x.cur, x.old].map(|i| t.depth[i].tex);
        let fresh = if fresh { 3 } else { 2 * (x.reset == 2) as u32 };
        let [color, way, before, out, mask] = [hdr.tex, t.motion.tex, old.tex, new.rw[0], t.mask.tex];
        let q = ids(x.f, &[color, depth, way, before, out, mask, was, held.tex, lock.rw[0], fresh, drift.tex]);
        cmd.dispatch_px(x.pl.get(self.pipe), &q, t.out[0], t.out[1]);
        Ok(())
    }
}
