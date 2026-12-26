use anyhow::Result;
use image::{ImageReader, Rgb, RgbImage, imageops};
use skald_asset::make::save_png;
use std::path::{Path, PathBuf};

const EACH: u32 = 224;
const GAP: u32 = 6;
const ACROSS: usize = 6;
const DARK: Rgb<u8> = Rgb([24, 25, 28]);

fn small(file: &Path) -> Option<RgbImage> {
    let whole = ImageReader::open(file).ok()?.with_guessed_format().ok()?.decode().ok()?.to_rgba8();
    let (w, h) = whole.dimensions();
    let most = w.max(h).max(1);
    let size = |x: u32| (x * EACH / most).max(1);
    let whole = imageops::resize(&whole, size(w), size(h), imageops::FilterType::Triangle);
    let mix = |over: u8, under: u8, a: u8| ((over as u32 * a as u32 + under as u32 * (255 - a as u32)) / 255) as u8;
    Some(RgbImage::from_fn(whole.width(), whole.height(), |x, y| {
        let p = whole.get_pixel(x, y);
        Rgb(std::array::from_fn(|k| mix(p[k], DARK[k], p[3])))
    }))
}
pub fn draw(files: &[PathBuf], to: &Path) -> Result<usize> {
    let across = files.len().clamp(1, ACROSS);
    let cell = EACH + GAP;
    let mut out = RgbImage::from_pixel(across as u32 * cell, files.len().div_ceil(across) as u32 * cell, DARK);
    for (i, file) in files.iter().enumerate() {
        let Some(one) = small(file) else { continue };
        let at = [(i % across) as u32 * cell + (EACH - one.width()) / 2, (i / across) as u32 * cell];
        imageops::replace(&mut out, &one, at[0].into(), (at[1] + (EACH - one.height()) / 2).into());
    }
    save_png(to, out.width(), out.height(), 3, &out)?;
    Ok(across)
}
