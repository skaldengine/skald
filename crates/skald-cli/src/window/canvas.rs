//! Malt Rechtecke und Schrift auf der CPU, weil es beim Laden noch keine fertigen Shader gibt.
use anyhow::{Context, Result};
use skald_asset::Texture;
use skald_core::{assets::Assets, files};

/// Schriftbild: Helligkeit ist der Abstand zum Rand der Buchstaben
pub struct Glyphs {
    data: Vec<u8>,
    w: u32,
    h: u32,
}
impl Glyphs {
    pub fn load(a: &Assets) -> Result<Option<Self>> {
        let png = a.cook.source("font.png");
        if files::exists(&png) {
            let i = image::load_from_memory(&files::read(&png)?).context("font.png")?.to_luma8();
            let (w, h) = i.dimensions();
            return Ok(Some(Self { data: i.into_raw(), w, h }));
        }
        let t = Texture::load(&a.cook.cooked.join("font.skt")).ok();
        Ok(t.map(|t| Self { w: t.size[0], h: t.size[1], data: t.data }))
    }
    /// Abstandswert zwischen vier Bildpunkten gemittelt
    fn sample(&self, u: f32, v: f32) -> f32 {
        let (tx, ty) = ((u * self.w as f32 - 0.5).max(0.0), (v * self.h as f32 - 0.5).max(0.0));
        let g = |x: u32, y: u32| self.data[(y.min(self.h - 1) * self.w + x.min(self.w - 1)) as usize] as f32 / 255.0;
        let (i, j, p, q) = (tx as u32, ty as u32, tx.fract(), ty.fract());
        (g(i, j) * (1.0 - p) + g(i + 1, j) * p) * (1.0 - q) + (g(i, j + 1) * (1.0 - p) + g(i + 1, j + 1) * p) * q
    }
    /// Deckung eines Buchstabens an der Stelle (u, v) seines Rechtecks, das `width` Punkte breit gemalt wird
    fn cover(&self, uv: [f32; 4], u: f32, v: f32, width: f32) -> f32 {
        let d = self.sample(uv[0] + (uv[2] - uv[0]) * u.clamp(0.0, 1.0), uv[1] + (uv[3] - uv[1]) * v.clamp(0.0, 1.0));
        // Breite des Übergangs: ein Bildpunkt
        let e = ((uv[2] - uv[0]) * self.w as f32 / width / 16.0).clamp(0.01, 0.4);
        ((d - 0.5) / e + 0.5).clamp(0.0, 1.0)
    }
}

pub struct Canvas {
    pub size: [u32; 2],
    /// RGBA, zeilenweise
    pub px: Vec<u8>,
    pub glyphs: Option<Glyphs>,
}
impl Canvas {
    /// Ein Zeichen der Oberfläche. `kind` 1 ist Schrift, alles andere ein Rechteck.
    pub fn paint(&mut self, r: [f32; 4], uv: [f32; 4], color: [f32; 4], kind: u32) {
        let glyphs = self.glyphs.as_ref().filter(|_| kind == 1);
        if kind == 1 && glyphs.is_none() {
            return;
        }
        let [w, h] = self.size;
        let (x0, y0) = (r[0].floor().max(0.0) as u32, r[1].floor().max(0.0) as u32);
        let (x1, y1) = (((r[0] + r[2]).ceil().max(0.0) as u32).min(w), ((r[1] + r[3]).ceil().max(0.0) as u32).min(h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = ((x as f32 + 0.5 - r[0]) / r[2], (y as f32 + 0.5 - r[1]) / r[3]);
                let a = color[3] * glyphs.map_or_else(|| edge(u, r[2]) * edge(v, r[3]), |g| g.cover(uv, u, v, r[2]));
                let o = ((y * w + x) * 4) as usize;
                for c in 0..3 {
                    self.px[o + c] = (self.px[o + c] as f32 * (1.0 - a) + color[c] * 255.0 * a) as u8;
                }
            }
        }
    }
    /// Alles abdunkeln, 0 = schwarz
    pub fn fade(&mut self, k: f32) {
        let f = (k * k * (3.0 - 2.0 * k) * 256.0) as u32;
        self.px.iter_mut().for_each(|p| *p = (*p as u32 * f >> 8) as u8);
    }
}
/// Deckung am Rand eines Rechtecks, `n` Punkte lang
fn edge(t: f32, n: f32) -> f32 {
    (t * n + 0.5).min((1.0 - t) * n + 0.5).clamp(0.0, 1.0)
}
