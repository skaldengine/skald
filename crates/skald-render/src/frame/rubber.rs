//! Gummi auf der Straße als Bild auf der Karte: nur neue Spuren wandern hinüber. Dazu eine kleine Karte, wo sie nach dem
//! Regen schon trocken gefahren ist. Ohne Strecke gibt es beide nicht.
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
    /// Trockene Spur: Bild und Fassung
    dry: Option<(Image, u64)>,
}
impl RubberMap {
    fn tend_dry(&mut self, gpu: &Gpu, cmd: &Cmd, v: &View) -> Result<()> {
        let Some(d) = &v.drying else {
            self.dry = None;
            return Ok(());
        };
        let fits = |i: &Image| i.size[..2] == [d.wide, d.high];
        if !self.dry.as_ref().is_some_and(|(i, _)| fits(i)) {
            let img = gpu.image(&ImageDesc::d2("drying", vk::Format::R8_UNORM, d.wide, d.high))?;
            self.dry = Some((img, u64::MAX));
        }
        if let Some((img, version)) = self.dry.as_mut().filter(|(_, version)| *version != d.version) {
            cmd.fill_part(img, &d.data, [0, 0], [d.wide, d.high]);
            cmd.sampled(&[img]);
            *version = d.version;
        }
        Ok(())
    }
    pub fn tend(&mut self, gpu: &Gpu, cmd: &Cmd, v: &View) -> Result<()> {
        self.tend_dry(gpu, cmd, v)?;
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
        if let (Some((i, _)), Some(dry)) = (&self.dry, &v.drying) {
            d.drying = (i.tex + 1) | dry.step.min(255) << 24;
        }
        let (Some(i), Some(r)) = (&self.img, &v.rubber) else { return };
        let r: &Rubber = &r.read().unwrap();
        (d.rubber, d.rubber_band, d.rubber_half) = (i.tex + 1, r.band as f32, r.half);
    }
}
