//! Hochskalieren auf Ausgabegröße, mit den Bildern davor als Gedächtnis. Glättet zugleich die Kanten.
use super::{Ctx, pipes::ids};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Upscale {
    pipe: Pipe,
}
impl Upscale {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("taa.slang", "taa") }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx) {
        let (t, hdr, new, old) = (x.t, &x.t.hdr[x.cur], &x.t.full.taa[x.cur], &x.t.full.taa[x.old]);
        cmd.scope("upscale", |cmd| {
            cmd.sampled(&[hdr, old, &t.motion]).storage(&[new]);
            let q = ids(x.f, &[hdr.tex, t.depth[x.cur].tex, t.motion.tex, old.tex, new.rw[0]]);
            cmd.dispatch_px(x.pl.get(self.pipe), &q, t.out[0], t.out[1]);
        });
    }
}
