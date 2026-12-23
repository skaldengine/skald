//! Volumennebel mit Lichtstrahlen: Licht in jeder Zelle vor der Kamera, dann entlang des Blicks aufsummiert.
use super::{Ctx, composite::numbers, pipes::F16, sky::Sky};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};

pub const SIZE: [u32; 3] = [160, 90, 72];

pub struct Fog {
    light: Pipe,
    sum: Pipe,
    /// Zwei abwechselnd für das Licht, dann die Summe
    img: [Image; 3],
}
impl Fog {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let mk = |n| gpu.image(&ImageDesc::d3(n, F16, SIZE[0], SIZE[1], SIZE[2]).storage());
        Ok(Self {
            light: pl.compute("composite.slang", "fog_light"),
            sum: pl.compute("composite.slang", "fog_sum"),
            img: [mk("fog a")?, mk("fog b")?, mk("fog sum")?],
        })
    }
    /// Licht je Zelle in diesem Bild, mal der Dichte
    pub fn light(&self, x: &Ctx) -> &Image {
        &self.img[x.cur]
    }
    pub fn sum(&self) -> &Image {
        &self.img[2]
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, sky: &Sky) {
        let (new, old, sum) = (&self.img[x.cur], &self.img[x.old], &self.img[2]);
        cmd.scope("fog", |cmd| {
            cmd.sampled(&[old]).storage(&[new]);
            let q = numbers(x, self, sky, 0, old.tex, new.rw[0]);
            cmd.dispatch(x.pl.get(self.light), &q, SIZE.map(|v| v.div_ceil(4)));
            cmd.sampled(&[new]).storage(&[sum]);
            let q = numbers(x, self, sky, 0, new.tex, sum.rw[0]);
            cmd.dispatch_px(x.pl.get(self.sum), &q, SIZE[0], SIZE[1]);
        });
    }
}
