use super::{Ctx, RayImages, pipes::ids};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

pub struct Reference {
    pipe: Pipe,
    sum: Option<[Image; 3]>,
    n: u32,
}
impl Reference {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("reference.slang", "gather"), sum: None, n: 0 }
    }
    pub fn prepare(&mut self, gpu: &Gpu, res: [u32; 2], on: bool, still: bool) -> Result<()> {
        if !on || self.sum.as_ref().is_some_and(|s| [s[0].w(), s[0].h()] != res) {
            self.sum.take().into_iter().flatten().for_each(|i| gpu.destroy_image(i));
        }
        if on && self.sum.is_none() {
            let mk =
                || gpu.image(&ImageDesc::d2("reference", vk::Format::R32G32B32A32_SFLOAT, res[0], res[1]).storage());
            self.sum = Some([mk()?, mk()?, mk()?]);
            self.n = 0;
        }
        self.n = if still { self.n } else { 0 };
        Ok(())
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, g: &RayImages) -> bool {
        let Some(sum) = &self.sum else { return false };
        let (t, out) = (x.t, &g.work[1]);
        cmd.scope("denoise", |cmd| {
            cmd.sampled(&g.noisy.each_ref()).storage(&sum.each_ref()).storage(&out.each_ref()).barrier();
            let [a, b, c] = g.noisy.each_ref().map(|i| i.tex);
            let [[d, e, h], [r, s, u]] = [sum, out].map(|all| all.each_ref().map(|i| i.rw[0]));
            let q = [a, b, c, d, e, h, r, s, u, self.n];
            cmd.dispatch_px(x.pl.get(self.pipe), &ids(x.f, &q), t.res[0], t.res[1]);
        });
        self.n += 1;
        true
    }
}
