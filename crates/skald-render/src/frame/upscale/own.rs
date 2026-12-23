//! Skalds eigenes Verfahren: ein einziger Schritt, läuft überall. Shader: taa.slang
use super::{
    super::{Ctx, Targets, pipes::ids},
    Upscaler,
};
use anyhow::Result;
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
        cmd.sampled(&[hdr, old, held, &t.motion, &t.mask]).storage(&[new, lock]);
        let [depth, was] = [x.cur, x.old].map(|i| t.depth[i].tex);
        // Nach einer neuen Renderauflösung gibt es noch keine alte Tiefe
        let fresh = if fresh { 3 } else { 2 * (x.reset == 2) as u32 };
        let pics = [hdr.tex, depth, t.motion.tex, old.tex, new.rw[0], t.mask.tex, was, held.tex, lock.rw[0], fresh];
        let q = ids(x.f, &pics);
        cmd.dispatch_px(x.pl.get(self.pipe), &q, t.out[0], t.out[1]);
        Ok(())
    }
}
