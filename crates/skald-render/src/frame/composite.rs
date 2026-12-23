//! Material, Licht, Himmel und Nebel zum fertigen Bild in Renderauflösung zusammensetzen.
use super::{
    Ctx,
    fog::Fog,
    pipes::{Ids, ids},
    sky::{self, Sky},
};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Composite {
    pipe: Pipe,
}
impl Composite {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("composite.slang", "composite") }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, sky: &Sky) {
        let hdr = &x.t.hdr[x.cur];
        cmd.scope("composite", |cmd| {
            cmd.sampled(&x.t.work[1].each_ref()).sampled(&[fog.sum()]).storage(&[hdr, &x.t.motion, &x.t.mask]);
            let q = numbers(x, fog, sky, hdr.rw[0], 0, 0);
            cmd.dispatch_px(x.pl.get(self.pipe), &q, x.t.res[0], x.t.res[1]);
        });
    }
}

/// Alle Schritte in composite.slang lesen dieselbe Liste. `hist`: Nebel des letzten Bildes oder die einzelnen Zellen
pub fn numbers(x: &Ctx, fog: &Fog, sky: &Sky, out_hdr: u32, hist: u32, out_fog: u32) -> Ids {
    let (t, cur, lit) = (x.t, x.cur, &x.t.work[1]);
    ids(
        x.f,
        &[
            t.depth[cur].tex,
            t.albedo.tex,
            t.normal[cur].tex,
            t.material.tex,
            t.emissive.tex,
            lit[0].tex,
            lit[1].tex,
            lit[2].tex,
            fog.sum().tex,
            out_hdr,
            hist,
            out_fog,
            fog.size[0],
            fog.size[1],
            fog.size[2],
            sky.img.rw[0],
            sky::SIZE[0],
            sky::SIZE[1],
            t.hzb.tex,
            t.motion.rw[0],
            fog.level(&t.hzb).to_bits(),
            t.mask.rw[0],
            x.skin,
        ],
    )
}
