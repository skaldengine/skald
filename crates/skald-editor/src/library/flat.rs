//! Vorschaubilder ohne Grafikkarte: Texturen, Himmel und die Kurve eines Klangs.
use super::thumbs::SIZE;
use anyhow::{Context, Result, ensure};
use egui::{Color32, ColorImage};
use image::imageops::FilterType;
use skald_core::scene::flat2d::Sheet;
use std::path::Path;

fn from(i: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i)
}
pub fn texture(p: &Path) -> Result<ColorImage> {
    // `thumbnail` mittelt über ganze Kästchen: schnell auch bei 4096 Punkten Kante
    Ok(from(&image::open(p)?.thumbnail(SIZE, SIZE).to_rgba8()))
}
/// Das erste Bild eines Prefabs für 2D. `None`: Es ist aus Modellen, das zeichnet das Studio
pub fn prefab(p: &Path) -> Option<Result<ColorImage>> {
    let t: toml::Table = std::fs::read_to_string(p).ok()?.parse().ok()?;
    let name = t.get("entity")?.as_array()?.iter().find_map(|e| {
        let s = e.get("sprite")?;
        s.as_str().or_else(|| s.get("image")?.as_str()).map(str::to_owned)
    })?;
    let root = p.parent()?.parent()?.to_owned();
    Some((|| {
        let s = Sheet::load(&name, |n| root.join(n).is_file(), |n| Ok(std::fs::read(root.join(n))?))?;
        let [x, y, w, h] = *s.atlas.cells.first().context("no picture")?;
        let c = &s.atlas.color;
        let all = image::RgbaImage::from_raw(c.w, c.h, c.px.clone()).context("broken picture")?;
        let cut = image::imageops::crop_imm(&all, x, y, w, h).to_image();
        Ok(from(&image::DynamicImage::from(cut).thumbnail(SIZE, SIZE).to_rgba8()))
    })())
}
/// Der Ausschnitt um den Horizont, belichtet auf die mittlere Helligkeit
pub fn sky(p: &Path) -> Result<ColorImage> {
    let i = image::open(p)?.to_rgb32f();
    let (w, h) = i.dimensions();
    let cut = image::imageops::crop_imm(&i, w / 4, h / 8, h * 5 / 8, h * 5 / 8).to_image();
    let s = image::imageops::resize(&cut, SIZE, SIZE, FilterType::Triangle);
    let n = (SIZE * SIZE) as f32;
    let mean = s.pixels().map(|p| (p[0] * 0.21 + p[1] * 0.72 + p[2] * 0.07 + 1e-5).ln()).sum::<f32>() / n;
    let k = 0.32 / mean.exp();
    let px = s.pixels().flat_map(|p| {
        let c = [0, 1, 2].map(|i| {
            let v = p[i] * k;
            ((v / (1.0 + v * 0.8)).powf(1.0 / 2.2) * 255.0) as u8
        });
        [c[0], c[1], c[2], 255]
    });
    let px: Vec<u8> = px.collect();
    Ok(ColorImage::from_rgba_unmultiplied([SIZE as usize; 2], &px))
}
pub fn sound(p: &Path) -> Result<ColorImage> {
    let wave = wave(p)?;
    let n = SIZE as usize;
    let mut img = ColorImage::filled([n, n], Color32::TRANSPARENT);
    let (low, high) = (crate::theme::ACCENT_DIM, crate::theme::ACCENT);
    let top = wave.iter().copied().fold(0.05, f32::max);
    // Balken statt Linie: Das liest sich auch klein
    let bars = 38;
    let step = n as f32 / bars as f32;
    for b in 0..bars {
        let part = &wave[b * wave.len() / bars..((b + 1) * wave.len() / bars).max(b * wave.len() / bars + 1)];
        let v = part.iter().copied().fold(0.0, f32::max) / top;
        let half = (v * n as f32 * 0.36).max(1.5);
        for x in (b as f32 * step) as usize..((b as f32 + 0.62) * step) as usize {
            for y in 0..n {
                let d = (y as f32 + 0.5 - n as f32 / 2.0).abs();
                if d < half {
                    img[(x, y)] = low.lerp_to_gamma(high, 1.0 - d / half);
                }
            }
        }
    }
    Ok(img)
}
/// Lautstärke in 1024 Stücken aus einer WAV-Datei
fn wave(p: &Path) -> Result<Vec<f32>> {
    let b = std::fs::read(p)?;
    ensure!(b.len() > 44 && &b[..4] == b"RIFF" && &b[8..12] == b"WAVE", "only .wav has a curve");
    let u16_at = |i: usize| b.get(i..i + 2).map(|v| u16::from_le_bytes([v[0], v[1]]));
    let (mut at, mut form, mut data) = (12, (1u16, 1u16, 16u16), None);
    while let (Some(id), Some(len)) = (b.get(at..at + 4), b.get(at + 4..at + 8)) {
        let len = u32::from_le_bytes(len.try_into()?) as usize;
        let body = at + 8;
        if id == b"fmt " {
            form = (u16_at(body), u16_at(body + 2), u16_at(body + 14)).into_some().context("broken header")?;
        } else if id == b"data" {
            data = Some(&b[body..(body + len).min(b.len())]);
        }
        at = body + len + len % 2;
    }
    let data = data.context("no samples")?;
    let bytes = (form.2 / 8).max(1) as usize;
    let one = |s: &[u8]| match (bytes, form.0) {
        (2, _) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
        (3, _) => i32::from_le_bytes([0, s[0], s[1], s[2]]) as f32 / 2147483648.0,
        (4, 3) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
        (4, _) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2147483648.0,
        _ => s[0] as f32 / 128.0 - 1.0,
    };
    let count = data.len() / bytes;
    ensure!(count > 0, "no samples");
    let cells = 1024.min(count);
    let cell = |i: usize| {
        let (a, e) = (i * count / cells, (i + 1) * count / cells);
        let sum: f32 = (a..e).map(|k| one(&data[k * bytes..(k + 1) * bytes]).powi(2)).sum();
        (sum / (e - a).max(1) as f32).sqrt()
    };
    Ok((0..cells).map(cell).collect())
}
trait IntoSome<T> {
    fn into_some(self) -> Option<T>;
}
impl<A, B, C> IntoSome<(A, B, C)> for (Option<A>, Option<B>, Option<C>) {
    fn into_some(self) -> Option<(A, B, C)> {
        Some((self.0?, self.1?, self.2?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sound_has_a_curve() {
        let p = std::env::temp_dir().join(format!("skald_wave_{}.wav", std::process::id()));
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\0\0\0\x02\0\x10\0data".to_vec();
        let s: Vec<i16> = (0..4096).map(|i| if i < 2048 { 0 } else { 16000 }).collect();
        b.extend((s.len() as u32 * 2).to_le_bytes());
        b.extend(s.iter().flat_map(|v| v.to_le_bytes()));
        std::fs::write(&p, b).unwrap();
        let w = wave(&p).unwrap();
        std::fs::remove_file(p).unwrap();
        assert_eq!(w.len(), 1024);
        assert!(w[100] == 0.0 && (w[900] - 0.488).abs() < 0.01);
    }
}
