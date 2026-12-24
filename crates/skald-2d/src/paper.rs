//! Ein gelesenes Bild im Hauptspeicher.
use anyhow::{Context, Result, ensure};

/// RGBA, Zeile für Zeile von oben
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Paper {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}
impl Paper {
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h, px: vec![0; (w * h * 4) as usize] }
    }
    pub fn filled(w: u32, h: u32, c: [u8; 4]) -> Self {
        Self { w, h, px: c.repeat((w * h) as usize) }
    }
    /// PNG oder JPEG
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let i = image::load_from_memory(bytes).context("cannot read this picture")?.into_rgba8();
        ensure!(i.width() <= 16384 && i.height() <= 16384, "the picture is larger than 16384 points");
        Ok(Self { w: i.width(), h: i.height(), px: i.into_raw() })
    }
    /// Dazu das erste Bild einer Datei aus Aseprite, ohne ihre Normalen und ihr Leuchten
    pub fn open(bytes: &[u8]) -> Result<Self> {
        match crate::aseprite::still(bytes) {
            Some(all) => all?.into_iter().next().flatten().context("this file has no picture"),
            None => Self::read(bytes),
        }
    }
    #[inline]
    pub fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let o = ((y * self.w + x) * 4) as usize;
        [self.px[o], self.px[o + 1], self.px[o + 2], self.px[o + 3]]
    }
    #[inline]
    pub fn set(&mut self, x: u32, y: u32, c: [u8; 4]) {
        let o = ((y * self.w + x) * 4) as usize;
        self.px[o..o + 4].copy_from_slice(&c);
    }
    /// Ausschnitt `from` (x, y, Breite, Höhe) nach `to` kopieren
    pub fn put(&mut self, src: &Paper, from: [u32; 4], to: [u32; 2]) {
        let n = (from[2] * 4) as usize;
        for y in 0..from[3] {
            let a = (((from[1] + y) * src.w + from[0]) * 4) as usize;
            let b = (((to[1] + y) * self.w + to[0]) * 4) as usize;
            self.px[b..b + n].copy_from_slice(&src.px[a..a + n]);
        }
    }
    /// Ist in diesem Ausschnitt überhaupt etwas zu sehen?
    pub fn is_clear(&self, r: [u32; 4]) -> bool {
        (0..r[3]).all(|y| (0..r[2]).all(|x| self.at(r[0] + x, r[1] + y)[3] == 0))
    }
}
