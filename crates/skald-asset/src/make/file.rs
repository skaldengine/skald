use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::Path;

pub(super) fn put(path: &Path, b: &[u8]) -> Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = skald_files::beside(path);
    std::fs::write(&tmp, b).with_context(|| format!("could not write {}", path.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("could not write {}", path.display()))
}

pub fn save_height(path: &Path, n: usize, min: f32, step: f32, y: impl Fn(f32, f32) -> f32 + Sync) -> Result<()> {
    let v: Vec<f32> =
        (0..n * n).into_par_iter().map(|i| y(min + (i / n) as f32 * step, min + (i % n) as f32 * step)).collect();
    let mut b = b"SKHF".to_vec();
    b.extend_from_slice(&(n as u32).to_le_bytes());
    [min, step].iter().chain(&v).for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
    put(path, &b)
}

pub fn save_png(path: &Path, w: u32, h: u32, channels: u8, px: &[u8]) -> Result<()> {
    use image::{ExtendedColorType as C, ImageEncoder, codecs::png::*};
    let mut b = vec![];
    let c = match channels {
        1 => C::L8,
        3 => C::Rgb8,
        _ => C::Rgba8,
    };
    PngEncoder::new_with_quality(&mut b, CompressionType::Default, FilterType::Adaptive).write_image(px, w, h, c)?;
    put(path, &b)
}
