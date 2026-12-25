//! Das Vorbild für Vergleiche: rohes Licht über viele Bilder gemittelt statt entrauscht, siehe `Quality::reference`.
use super::{Ctx, RayImages, pipes::ids};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

pub struct Reference {
    pipe: Pipe,
    /// Entsteht erst, wenn jemand danach fragt
    sum: Option<[Image; 3]>,
    n: u32,
}
impl Reference {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("reference.slang", "gather"), sum: None, n: 0 }
    }
    /// `still`: Kamera und Szene sind wie im letzten Bild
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
    /// Legt das Mittel dorthin, wo sonst das Entrauschte liegt. `false`: ausgeschaltet
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, g: &RayImages) -> bool {
        let Some(sum) = &self.sum else { return false };
        let (t, out) = (x.t, &g.work[1]);
        cmd.scope("denoise", |cmd| {
            cmd.sampled(&g.noisy.each_ref()).storage(&sum.each_ref()).storage(&out.each_ref()).barrier();
            let mut q: Vec<u32> = g.noisy.iter().map(|i| i.tex).collect();
            q.extend(sum.iter().chain(out).map(|i| i.rw[0]));
            q.push(self.n);
            cmd.dispatch_px(x.pl.get(self.pipe), &ids(x.f, &q), t.res[0], t.res[1]);
        });
        self.n += 1;
        true
    }
}
