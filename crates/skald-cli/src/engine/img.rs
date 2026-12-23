//! Aufgenommene Bilder: speichern, laden, verkleinern und als Bogen anordnen.
use anyhow::{Context, Result};
use std::path::Path;

#[derive(Clone)]
pub struct Img {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Img {
    pub fn save(&self, p: &Path) -> Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let rgb: Vec<u8> = self.px.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
        // Daneben schreiben und umbenennen: nie ein halbes Bild, und Hardlinks auf das alte bleiben unberührt
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        let kind = image::ImageFormat::from_path(p).unwrap_or(image::ImageFormat::Png);
        image::save_buffer_with_format(&tmp, &rgb, self.w, self.h, image::ExtendedColorType::Rgb8, kind)
            .map_err(anyhow::Error::from)
            .and_then(|()| Ok(std::fs::rename(&tmp, p)?))
            .inspect_err(|_| drop(std::fs::remove_file(&tmp)))
            .with_context(|| format!("could not write {}", p.display()))
    }
    pub fn load(p: &Path) -> Result<Self> {
        let i = image::open(p).with_context(|| format!("{}", p.display()))?.to_rgba8();
        Ok(Self { w: i.width(), h: i.height(), px: i.into_raw() })
    }
    /// Verkleinern um einen ganzen Faktor, gemittelt.
    pub fn half(&self, k: u32) -> Self {
        let k = k.max(1);
        let (w, h) = (self.w / k, self.h / k);
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 4];
                for j in 0..k {
                    for i in 0..k {
                        let o = (((y * k + j) * self.w + x * k + i) * 4) as usize;
                        (0..4).for_each(|c| s[c] += self.px[o + c] as u32);
                    }
                }
                px.extend(s.map(|v| (v / (k * k)) as u8));
            }
        }
        Self { w, h, px }
    }
    /// Ausschnitt: links, oben, Breite, Höhe. Fehlt etwas, 640 × 400 aus der Mitte
    pub fn cut(&self, c: &[u32]) -> Self {
        let (w, h) = (c.get(2).map_or(640, |v| *v).min(self.w), c.get(3).map_or(400, |v| *v).min(self.h));
        let x = c.first().map_or((self.w - w) / 2, |v| *v).min(self.w - w);
        let y = c.get(1).map_or((self.h - h) / 2, |v| *v).min(self.h - h);
        let row = |r: u32| {
            let s = (((y + r) * self.w + x) * 4) as usize;
            self.px[s..s + w as usize * 4].iter().copied()
        };
        Self { w, h, px: (0..h).flat_map(row).collect() }
    }
    /// Mehrere Bilder als Raster mit `cols` Spalten.
    pub fn sheet(v: &[Img], cols: u32) -> Self {
        let (w, h, g) = (v[0].w, v[0].h, 6);
        let cols = cols.min(v.len() as u32).max(1);
        let rows = (v.len() as u32).div_ceil(cols);
        let (fw, fh) = (cols * w + (cols - 1) * g, rows * h + (rows - 1) * g);
        let mut px = [16u8, 16, 18, 255].repeat((fw * fh) as usize);
        for (k, i) in v.iter().enumerate() {
            let (x, y) = (k as u32 % cols * (w + g), k as u32 / cols * (h + g));
            for r in 0..h.min(i.h) {
                let (d, s) = ((((y + r) * fw + x) * 4) as usize, (r * i.w * 4) as usize);
                let n = (w.min(i.w) * 4) as usize;
                px[d..d + n].copy_from_slice(&i.px[s..s + n]);
            }
        }
        Self { w: fw, h: fh, px }
    }
}
