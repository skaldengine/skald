//! Der Himmel als Rundumbild mit Mip-Stufen, für Hintergrund, Spiegelungen und Umgebungslicht.
use super::{
    Ctx,
    mips::mips,
    pipes::{F16, ids},
};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};

pub const SIZE: [u32; 2] = [512, 256];

pub struct Sky {
    pipe: Pipe,
    pub img: Image,
}
impl Sky {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            pipe: pl.compute("composite.slang", "sky"),
            img: gpu.image(&ImageDesc::d2("sky", F16, SIZE[0], SIZE[1]).mips(8).storage())?,
        })
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx) {
        cmd.storage(&[&self.img]);
        // Plätze wie in `composite::numbers`, der Shader liest dieselbe Struktur
        let mut a = [0u32; 19];
        a[15] = self.img.rw[0];
        (a[16], a[17]) = (SIZE[0], SIZE[1]);
        cmd.dispatch_px(x.pl.get(self.pipe), &ids(x.f, &a), SIZE[0], SIZE[1]);
        mips(cmd, &self.img);
    }
}
