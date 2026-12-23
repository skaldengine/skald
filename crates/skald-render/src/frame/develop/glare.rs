//! Streulicht des Objektivs: Spiegelbilder, Streifen, Staub. Das Überstrahlen selbst steht in `post`.
use super::{FILE, Push, data::DevelopGpu, size};
use crate::frame::{Ctx, pipes::F16, targets::Full};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

pub struct Glare {
    glare: Pipe,
    dirt: Pipe,
    img: Option<([u32; 2], Image)>,
    dust: Image,
    painted: bool,
}
impl Glare {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            glare: pl.compute(FILE, "glare"),
            dirt: pl.compute(FILE, "dirt"),
            img: None,
            dust: gpu.image(&ImageDesc::d2("lens dirt", vk::Format::R8_UNORM, 960, 540).storage())?,
            painted: false,
        })
    }
    pub fn fit(&mut self, gpu: &Gpu, out: [u32; 2]) -> Result<()> {
        if self.img.as_ref().is_none_or(|i| i.0 != out) {
            let d = ImageDesc::d2("glare", F16, (out[0] / 4).max(2), (out[1] / 4).max(2)).storage();
            let new = (out, gpu.image(&d)?);
            self.img.replace(new).into_iter().for_each(|i| gpu.destroy_image(i.1));
        }
        Ok(())
    }
    /// Staub malen, wenn ihn zum ersten Mal jemand sehen will
    pub fn paint(&mut self, cmd: &Cmd, x: &Ctx, d: &mut DevelopGpu) {
        if x.v.env.glare.dirt <= 0.0 {
            return;
        }
        if !self.painted {
            cmd.storage(&[&self.dust]);
            let q = Push { f: x.f, dst: self.dust.rw[0], size: size(&self.dust), ..bytemuck::Zeroable::zeroed() };
            cmd.dispatch_px(x.pl.get(self.dirt), &q, self.dust.w(), self.dust.h());
            self.painted = true;
        }
        cmd.sampled(&[&self.dust]);
        d.dirt_map = self.dust.tex;
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, q: &Push, d: &mut DevelopGpu, t: &Full) {
        let g = &x.v.env.glare;
        let Some((_, img)) = self.img.as_ref().filter(|_| g.flares > 0.0 || g.streak > 0.0) else { return };
        cmd.scope("glare", |cmd| {
            let (fine, wide) = (&t.bloom[2], &t.bloom[3]);
            cmd.sampled(&[fine, wide]).storage(&[img]);
            let q = Push { src: fine.tex, aux: wide.tex, dst: img.rw[0], size: size(img), ..*q };
            cmd.dispatch_px(x.pl.get(self.glare), &q, img.w(), img.h());
            cmd.sampled(&[img]);
        });
        d.glare_map = img.tex;
    }
}
