//! Himmel aus HDR-Rundumbildern.
use super::{Format, Plane, Texture, pack};
use crate::room::with_room;
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use std::path::Path;

/// Himmel aus einem HDR-Rundumbild. Die Sonnenscheibe wird gekappt, die Sonne macht die Engine selbst.
/// `mean` ist das mittlere Licht der oberen Hälfte.
pub fn cook_sky(path: &Path) -> Result<Texture> {
    let [w, h] = Plane::size(path)?;
    with_room(w as u64 * h as u64 * 40, || cook(path))
}
fn cook(path: &Path) -> Result<Texture> {
    let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
    r.no_limits();
    let img = r.decode().with_context(|| format!("{} cannot be read", path.display()))?.into_rgb32f();
    let (w, h) = (img.width() as usize, img.height() as usize);
    ensure!(
        w == h * 2 && w.is_power_of_two(),
        "{}: a sky must be twice as wide as high, with a width of 1024, 2048, 4096 or 8192",
        path.display()
    );
    let raw = img.into_raw();
    let mut mean = [0.0f64; 4];
    let mut sum = 0.0f64;
    for y in 0..h / 2 {
        let a = (std::f64::consts::PI * (y as f64 + 0.5) / h as f64).sin();
        for p in raw[y * w * 3..(y + 1) * w * 3].chunks_exact(3) {
            let l = p.iter().fold(0.0f32, |a, b| a.max(*b));
            let k = if l > 12.0 { 12.0 / l } else { 1.0 };
            for i in 0..3 {
                mean[i] += (p[i] * k) as f64 * a;
            }
            sum += a;
        }
    }
    let mean = mean.map(|v| (v / sum) as f32);
    let top = mean.iter().fold(0.0f32, |a, b| a.max(*b)) * 24.0;
    let px = raw
        .par_chunks_exact(3)
        .map(|p| {
            let l = p[0].max(p[1]).max(p[2]);
            let k = if l > top { top / l } else { 1.0 };
            [p[0] * k, p[1] * k, p[2] * k, 1.0]
        })
        .collect();
    Ok(pack(Plane { w, h, px }.chain(), Format::Bc6h, mean))
}
