use super::{Ctx, composite::numbers, later::Later, pipes::F16, sky::Sky};
use crate::Level;
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};
use std::sync::Arc;

const SIZES: [[u32; 3]; 5] = [[96, 54, 40], [96, 54, 40], [128, 72, 56], [160, 90, 72], [240, 135, 96]];

pub struct Fog {
    light: Pipe,
    sum: Pipe,
    pub size: [u32; 3],
    img: [Image; 3],
    coming: Later<([u32; 3], [Image; 3])>,
    left: Option<Image>,
    fresh: bool,
}
impl Fog {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines, rays: bool) -> Result<Self> {
        let size = if rays { SIZES[Level::High as usize] } else { [1; 3] };
        Ok(Self {
            light: pl.compute("composite.slang", "fog_light"),
            sum: pl.compute("composite.slang", "fog_sum"),
            size,
            img: images(gpu, size)?,
            coming: Later::default(),
            left: None,
            fresh: true,
        })
    }
    pub fn sum(&self) -> &Image {
        &self.img[2]
    }
    pub fn level(&self, hzb: &Image) -> f32 {
        (hzb.w() / self.size[0]).max(1).ilog2() as f32 + 1.0
    }
    pub fn light(&self, cur: usize) -> &Image {
        &self.img[cur]
    }
    pub fn fit(&mut self, gpu: &Arc<Gpu>, level: Level, n: u64, live: bool) -> Result<()> {
        self.left.take().into_iter().for_each(|i| gpu.destroy_image(i));
        let want = level.of(SIZES);
        if want != self.size {
            let g = gpu.clone();
            self.coming.want(move || Ok((want, images(&g, want)?)));
        }
        let Some((size, img)) = self.coming.take(live)? else { return Ok(()) };
        if size != want || size == self.size {
            img.into_iter().for_each(|i| gpu.destroy_image(i));
            return Ok(());
        }
        let [a, b, sum] = std::mem::replace(&mut self.img, img);
        let (keep, drop) = if n & 1 == 0 { (b, a) } else { (a, b) };
        (self.size, self.left, self.fresh) = (size, Some(keep), true);
        [drop, sum].into_iter().for_each(|i| gpu.destroy_image(i));
        Ok(())
    }
    pub fn last(&mut self, cmd: &Cmd) -> &Image {
        if std::mem::take(&mut self.fresh) {
            cmd.clear(&self.img[2]);
        }
        &self.img[2]
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, sky: &Sky) {
        let (new, sum) = (&self.img[x.cur], &self.img[2]);
        let old = self.left.as_ref().unwrap_or(&self.img[x.old]);
        cmd.scope("fog", |cmd| {
            cmd.sampled(&[old, &x.t.hzb]).storage(&[new]);
            let q = numbers(x, self, sky, 0, old.tex, new.rw[0]);
            cmd.dispatch(x.pl.get(self.light), &q, self.size.map(|v| v.div_ceil(4)));
            cmd.sampled(&[new]).storage(&[sum]);
            let q = numbers(x, self, sky, 0, new.tex, sum.rw[0]);
            cmd.dispatch_px(x.pl.get(self.sum), &q, self.size[0], self.size[1]);
        });
    }
}
fn images(gpu: &Gpu, [w, h, d]: [u32; 3]) -> Result<[Image; 3]> {
    let mk = |n| gpu.image(&ImageDesc::d3(n, F16, w, h, d).storage());
    Ok([mk("fog a")?, mk("fog b")?, mk("fog sum")?])
}
