//! Gummi auf der Straße als Bild auf der Karte: nur neue Spuren wandern hinüber. Ohne Strecke gibt es das Bild nicht.
use crate::{Rubber, View, gpu_types::FrameGpu, rubber::WIDE};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, vk};

/// So viele Zeilen einer ganzen Karte kommen je Bild
const ROWS: u32 = 96;

#[derive(Default)]
pub struct RubberMap {
    img: Option<Image>,
    of: (u32, u32),
    version: u64,
    /// Zeilen, die noch von der ganzen Karte fehlen
    next: u32,
}
impl RubberMap {
    pub fn tend(&mut self, gpu: &Gpu, cmd: &Cmd, v: &View) -> Result<()> {
        let Some(r) = &v.rubber else {
            self.img = None;
            return Ok(());
        };
        let r = r.read().unwrap();
        let of = (r.high, r.band);
        if self.img.is_none() || self.of != of {
            let img = gpu.image(&ImageDesc::d2("rubber", vk::Format::R8_UNORM, WIDE, r.high))?;
            cmd.clear(&img);
            (self.img, self.of, self.version, self.next) = (Some(img), of, r.version, 0);
        }
        let Some(img) = &self.img else { return Ok(()) };
        match r.since(self.version) {
            Some(all) => all.for_each(|c| cmd.fill_part(img, &r.cut(c), [c[0], c[1]], [c[2] - c[0], c[3] - c[1]])),
            None => self.next = 0,
        }
        self.version = r.version;
        if self.next < r.high {
            let end = (self.next + ROWS).min(r.high);
            cmd.fill_part(img, &r.cut([0, self.next, WIDE, end]), [0, self.next], [WIDE, end - self.next]);
            self.next = end;
        }
        cmd.sampled(&[img]);
        Ok(())
    }
    pub fn fill(&self, d: &mut FrameGpu, v: &View) {
        let (Some(i), Some(r)) = (&self.img, &v.rubber) else { return };
        let r: &Rubber = &r.read().unwrap();
        (d.rubber, d.rubber_band, d.rubber_half) = (i.tex + 1, r.band as f32, r.half);
    }
}
