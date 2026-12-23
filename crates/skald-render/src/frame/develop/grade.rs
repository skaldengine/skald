//! Farbtabelle: Weißabgleich, Tonkurve, Kurven und LUT als ein Würfel, in dem das fertige Bild einmal nachschlägt.
use super::{
    FILE, Push,
    data::{Curves, Recipe},
};
use crate::frame::{Ctx, pipes::F16};
use anyhow::Result;
use bytemuck::Zeroable;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};

/// Kante, wie `TABLE` in shaders/develop_types.slang
const SIZE: u32 = 48;

pub struct Grade {
    pipe: Pipe,
    pub img: Image,
    /// Woraus die Tabelle gerade gebacken ist
    last: Option<(Recipe, Curves)>,
    /// Übersetzter Shader, aus dem sie stammt
    with: u64,
}
impl Grade {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let d = ImageDesc::d3("grade", F16, SIZE, SIZE, SIZE).storage();
        Ok(Self { pipe: pl.compute(FILE, "grade_bake"), img: gpu.image(&d)?, last: None, with: 0 })
    }
    /// `d`: Adresse von `Develop`
    pub fn bake(&mut self, cmd: &Cmd, x: &Ctx, r: &Recipe, c: &Curves, d: u64) {
        use skald_gpu::vk::Handle;
        let pipe = x.pl.get(self.pipe);
        if self.with == pipe.as_raw() && self.last.as_ref().is_some_and(|l| l.0 == *r && l.1 == *c) {
            return;
        }
        cmd.storage(&[&self.img]);
        let q = Push { f: x.f, d, dst: self.img.rw[0], ..Zeroable::zeroed() };
        cmd.dispatch(pipe, &q, [SIZE.div_ceil(4); 3]);
        (self.last, self.with) = (Some((*r, *c)), pipe.as_raw());
    }
}
