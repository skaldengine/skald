use super::{
    Ctx, RayImages,
    fog::Fog,
    pipes::{Ids, ids},
    sky::{self, Sky},
};
use crate::{ScreenAt, View};
use anyhow::Result;
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Composite {
    pipe: Pipe,
    own: Option<Pipe>,
}
fn own(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_composite.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "composite"))
}
fn styles(v: &View) -> usize {
    v.screens.iter().take_while(|s| s.at == ScreenAt::Light).count()
}
impl Composite {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("composite.slang", "composite"), own: own(pl) }
    }
    pub fn want_own(&mut self, pl: &mut Pipelines, v: &View) -> Result<()> {
        if self.own.is_none() && styles(v) > 0 {
            self.own = own(pl);
            if self.own.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages, (fog, sky): (&Fog, &Sky), mirrored: bool) {
        let hdr = &x.t.hdr[x.cur];
        cmd.scope("composite", |cmd| {
            cmd.sampled(&g.work[1].each_ref()).sampled(&[fog.sum()]).storage(&[hdr, &x.t.motion, &x.t.mask]);
            let (way, drift) = (&g.work[0][1], &g.drift);
            if mirrored {
                cmd.sampled(&[way]).storage(&[drift]);
            }
            let [way, drift] = if mirrored { [way.tex, drift.rw[0]] } else { [0; 2] };
            let q = numbers(x, fog, sky, hdr.rw[0], way, drift);
            let pipe = self.own.filter(|_| styles(x.v) > 0).unwrap_or(self.pipe);
            cmd.dispatch_px(x.pl.get(pipe), &q, x.t.res[0], x.t.res[1]);
        });
    }
}

pub fn numbers(x: &Ctx, fog: &Fog, sky: &Sky, out_hdr: u32, more: u32, out_more: u32) -> Ids {
    let (t, cur, g) = (x.t, x.cur, x.t.read(x.cur));
    ids(
        x.f,
        &[
            t.depth[cur].tex,
            g.albedo,
            g.normal,
            g.material,
            g.emissive,
            g.around,
            g.mirror,
            g.sun,
            fog.sum().tex,
            out_hdr,
            more,
            out_more,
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
            x.looks[3],
            x.expo as u32,
            (x.expo >> 32) as u32,
            styles(x.v) as u32,
        ],
    )
}
