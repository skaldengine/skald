//! Erzeugtes auf die Platte schreiben: PNG-Bilder und Höhenkarten (`.hgt`).
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::Path;

/// Erst daneben schreiben, dann umbenennen: Der Dev-Modus sieht nie eine halbe Datei.
pub(super) fn put(path: &Path, b: &[u8]) -> Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = skald_files::beside(path);
    std::fs::write(&tmp, b).with_context(|| format!("could not write {}", path.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("could not write {}", path.display()))
}

/// Höhenkarte: Quadrat aus n×n Werten ab `min` in Schritten von `step` Metern.
pub fn save_height(path: &Path, n: usize, min: f32, step: f32, y: impl Fn(f32, f32) -> f32 + Sync) -> Result<()> {
    let v: Vec<f32> =
        (0..n * n).into_par_iter().map(|i| y(min + (i / n) as f32 * step, min + (i % n) as f32 * step)).collect();
    let mut b = b"SKHF".to_vec();
    b.extend_from_slice(&(n as u32).to_le_bytes());
    [min, step].iter().chain(&v).for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
    put(path, &b)
}

/// PNG mit 1, 3 oder 4 Kanälen
pub fn save_png(path: &Path, w: u32, h: u32, channels: u8, px: &[u8]) -> Result<()> {
    put(path, &png(w, h, channels, px)?)
}
const END: &[u8] = b"\0\0\0\0IEND\xae\x42\x60\x82";
const SIGNED: &[u8] = b"\0\0\0\x0etEXtSoftware\0Skald\xf1\x44\xff\x66\0\0\0\0IEND\xae\x42\x60\x82";

pub(super) fn save_signed(path: &Path, w: u32, h: u32, channels: u8, px: &[u8]) -> Result<()> {
    let mut b = png(w, h, channels, px)?;
    if b.ends_with(END) {
        b.truncate(b.len() - END.len());
        b.extend(SIGNED);
    }
    put(path, &b)
}
pub fn is_signed(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|b| b.ends_with(SIGNED))
}
fn png(w: u32, h: u32, channels: u8, px: &[u8]) -> Result<Vec<u8>> {
    use image::{ExtendedColorType as C, ImageEncoder, codecs::png::*};
    let mut b = vec![];
    let c = match channels {
        1 => C::L8,
        3 => C::Rgb8,
        _ => C::Rgba8,
    };
    PngEncoder::new_with_quality(&mut b, CompressionType::Default, FilterType::Adaptive).write_image(px, w, h, c)?;
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_says_that_the_engine_made_it() {
        let d = std::env::temp_dir().join(format!("skald_signed_{}", std::process::id()));
        let (own, other) = (d.join("own.png"), d.join("other.png"));
        let px = [10, 20, 30, 40, 50, 60];
        save_signed(&own, 2, 1, 3, &px).unwrap();
        save_png(&other, 2, 1, 3, &px).unwrap();
        assert!(is_signed(&own) && !is_signed(&other) && !is_signed(&d.join("none.png")));
        assert_eq!(image::open(&own).unwrap().to_rgb8().into_raw(), px);
        std::fs::remove_dir_all(d).unwrap();
    }
}
