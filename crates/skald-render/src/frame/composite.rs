//! Material, Licht, Himmel und Nebel zum fertigen Bild in Renderauflösung zusammensetzen.
use super::{
    Ctx,
    fog::Fog,
    pipes::{Ids, ids},
    sky::{self, Sky},
};
use crate::{ScreenAt, View};
use anyhow::Result;
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Composite {
    pipe: Pipe,
    /// Derselbe Schritt, in dem ein Shader des Spiels beleuchtet
    own: Option<Pipe>,
}
fn own(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_composite.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "composite"))
}
/// So viele Beleuchtungen des Spiels sind zu sehen. Sie stehen in der Liste vorn
fn styles(v: &View) -> usize {
    v.screens.iter().take_while(|s| s.at == ScreenAt::Light).count()
}
impl Composite {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("composite.slang", "composite"), own: own(pl) }
    }
    /// Das Spiel hat inzwischen einen Shader bekommen, der beleuchtet
    pub fn want_own(&mut self, pl: &mut Pipelines, v: &View) -> Result<()> {
        if self.own.is_none() && styles(v) > 0 {
            self.own = own(pl);
            if self.own.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, sky: &Sky) {
        let hdr = &x.t.hdr[x.cur];
        cmd.scope("composite", |cmd| {
            cmd.sampled(&x.t.work[1].each_ref()).sampled(&[fog.sum()]).storage(&[hdr, &x.t.motion, &x.t.mask]);
            let q = numbers(x, fog, sky, hdr.rw[0], 0, 0);
            let pipe = self.own.filter(|_| styles(x.v) > 0).unwrap_or(self.pipe);
            cmd.dispatch_px(x.pl.get(pipe), &q, x.t.res[0], x.t.res[1]);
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
            x.looks[3],
            x.expo as u32,
            (x.expo >> 32) as u32,
            styles(x.v) as u32,
        ],
    )
}
