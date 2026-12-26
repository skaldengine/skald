use anyhow::{Context, Result, ensure};
use image::{ImageReader, RgbImage, imageops};
use skald_asset::make::save_png;
use skald_fetch::free::{Asset, NAME, Offer};
use std::{fs, path::Path};

const FLAT: [u8; 3] = [128, 127, 255];
const ROUGH: [u8; 3] = [255, 200, 0];
const HALF: [u8; 3] = [128; 3];

fn open(offer: &Offer, from: &Path, stem: &str) -> Result<Option<RgbImage>> {
    let Some(piece) = offer.has(stem) else { return Ok(None) };
    let picture = ImageReader::open(from.join(&piece.name))?.with_guessed_format()?.decode();
    let picture = picture.with_context(|| format!("the picture {} cannot be read", piece.name))?;
    Ok(Some(picture.to_rgb8()))
}
fn near(x: u32) -> u32 {
    let up = x.next_power_of_two();
    (if up - x > x - up / 2 { up / 2 } else { up }).clamp(16, 4096)
}
pub fn squared(picture: RgbImage, edge: u32) -> RgbImage {
    let (w, h) = picture.dimensions();
    let times = (w.max(h) as f32 / w.min(h).max(1) as f32).round().clamp(1.0, 8.0) as u32;
    let (across, down) = if w < h { (times, 1) } else { (1, times) };
    let picture = match times {
        1 => picture,
        _ => RgbImage::from_fn(w * across, h * down, |x, y| *picture.get_pixel(x % w, y % h)),
    };
    if picture.dimensions() == (edge, edge) {
        return picture;
    }
    imageops::resize(&picture, edge, edge, imageops::FilterType::Triangle)
}
pub fn metres(asset: &Asset) -> f32 {
    let most = asset.metres.iter().copied().fold(0.0, f32::max);
    if most > 0.01 { (most * 100.0).round() / 100.0 } else { 2.0 }
}
pub fn make(game: &Path, name: &str, asset: &Asset, offer: &Offer, from: &Path) -> Result<()> {
    let base = open(offer, from, "base")?.context("the picture with the colours is missing")?;
    let edge = near(base.width().max(base.height()));
    let normal = match open(offer, from, "norm_dx")? {
        Some(normal) => Some(normal),
        None => open(offer, from, "norm_gl")?.map(|mut normal| {
            normal.pixels_mut().for_each(|p| p[1] = 255 - p[1]);
            normal
        }),
    };
    let (orm, height) = (open(offer, from, "orm")?, open(offer, from, "height")?);
    let dir = game.join("textures");
    for (end, picture, or) in [("base", Some(base), HALF), ("norm", normal, FLAT), ("orm", orm, ROUGH)] {
        let picture = picture.map_or_else(|| RgbImage::from_pixel(edge, edge, or.into()), |p| squared(p, edge));
        save_png(&dir.join(format!("{name}_{end}.png")), edge, edge, 3, &picture)?;
    }
    let height = height.map_or_else(|| RgbImage::from_pixel(edge, edge, HALF.into()), |p| squared(p, edge));
    let grey: Vec<u8> = height.pixels().map(|p| p[0]).collect();
    save_png(&dir.join(format!("{name}_height.png")), edge, edge, 1, &grey)
}
pub fn table(game: &Path, name: &str, asset: &Asset) -> Result<()> {
    let file = game.join("materials").join(format!("{name}.toml"));
    ensure!(!file.exists(), "materials/{name}.toml is already there and holds other materials, take another name");
    fs::create_dir_all(game.join("materials"))?;
    let (title, size) = (&asset.title, metres(asset));
    let text = format!("# {title}, from {NAME}\n[{name}]\na = {{ set = \"{name}\", size = {size:?} }}\n");
    skald_edit::write(&file, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_picture_is_repeated_until_it_is_square() {
        let picture = RgbImage::from_fn(4, 2, |x, y| image::Rgb([x as u8 * 10, y as u8 * 10, 0]));
        let square = squared(picture, 4);
        assert_eq!(square.dimensions(), (4, 4));
        assert_eq!([square.get_pixel(3, 1).0, square.get_pixel(3, 3).0], [[30, 10, 0]; 2]);
        assert_eq!(squared(RgbImage::new(100, 97), 128).dimensions(), (128, 128));
    }
}
