//! Bilder umrechnen: Deckkraft hinein, Rauheit und Metall zusammen, Höhen zu Normalen.
use image::{Rgba, RgbaImage, imageops};

fn fit(i: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    if i.dimensions() == (w, h) { i.clone() } else { imageops::resize(i, w, h, imageops::FilterType::Triangle) }
}
/// Farbbild mit der Deckkraft aus einem zweiten: aus dessen Durchsichtigkeit, sonst aus der Helligkeit, weiß deckt
pub fn opaque(base: Option<&RgbaImage>, mask: &RgbaImage) -> RgbaImage {
    let size = |i: &RgbaImage| i.width() as u64 * i.height() as u64;
    let (w, h) = base.filter(|b| size(b) >= size(mask)).unwrap_or(mask).dimensions();
    let own = mask.pixels().any(|p| p[3] < 250);
    let mask = fit(mask, w, h);
    let mut out = base.map_or_else(|| RgbaImage::from_pixel(w, h, Rgba([255; 4])), |b| fit(b, w, h));
    for (o, m) in out.pixels_mut().zip(mask.pixels()) {
        o[3] = if own { m[3] } else { ((m[0] as u32 * 54 + m[1] as u32 * 183 + m[2] as u32 * 19) / 256) as u8 };
    }
    out
}
/// Rauheit in Grün und Metall in Blau, wie glTF es will. `flip`: Das erste Bild zeigt Glätte
pub fn orm(rough: Option<&RgbaImage>, flip: bool, metal: Option<&RgbaImage>) -> RgbaImage {
    let edge = |k: fn(&RgbaImage) -> u32| [rough, metal].into_iter().flatten().map(k).max().unwrap_or(1);
    let (w, h) = (edge(|i| i.width()), edge(|i| i.height()));
    let (r, m) = (rough.map(|i| fit(i, w, h)), metal.map(|i| fit(i, w, h)));
    RgbaImage::from_fn(w, h, |x, y| {
        let g = r.as_ref().map_or(255, |i| i.get_pixel(x, y)[1]);
        let b = m.as_ref().map_or(255, |i| i.get_pixel(x, y)[2]);
        Rgba([255, if flip { 255 - g } else { g }, b, 255])
    })
}
/// Höhen statt Normalen: alle Kanäle gleich
pub fn is_grey(i: &RgbaImage) -> bool {
    i.pixels().all(|p| p[0].abs_diff(p[1]) < 6 && p[1].abs_diff(p[2]) < 6)
}
/// Normalen aus Höhen, grün nach oben wie in glTF
pub fn relief(i: &RgbaImage) -> RgbaImage {
    let (w, h) = i.dimensions();
    let at = |x: u32, y: u32| i.get_pixel(x % w, y % h)[0] as f32 / 255.0;
    RgbaImage::from_fn(w, h, |x, y| {
        let (dx, dy) = (at(x + 1, y) - at(x + w - 1, y), at(x, y + h - 1) - at(x, y + 1));
        let n = glam::Vec3::new(-2.0 * dx, -2.0 * dy, 1.0).normalize() * 0.5 + 0.5;
        let [r, g, b] = n.to_array().map(|v| (v * 255.0).round() as u8);
        Rgba([r, g, b, 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(v: &[[u8; 4]]) -> RgbaImage {
        RgbaImage::from_fn(v.len() as u32, 1, |x, _| Rgba(v[x as usize]))
    }
    #[test]
    fn a_white_mask_covers_and_a_black_one_cuts() {
        let o = opaque(Some(&row(&[[9, 8, 7, 255]; 2])), &row(&[[255; 4], [0, 0, 0, 255]]));
        assert_eq!((o.get_pixel(0, 0).0, o.get_pixel(1, 0).0), ([9, 8, 7, 255], [9, 8, 7, 0]));
        let o = opaque(None, &row(&[[0, 0, 0, 200], [0, 0, 0, 0]]));
        assert_eq!((o.get_pixel(0, 0).0, o.get_pixel(1, 0)[3]), ([255, 255, 255, 200], 0));
    }
    #[test]
    fn smooth_becomes_rough() {
        let o = orm(Some(&row(&[[200, 200, 200, 255]])), true, None);
        assert_eq!(o.get_pixel(0, 0).0, [255, 55, 255, 255]);
    }
    #[test]
    fn a_slope_leans_away_from_the_height() {
        let up = row(&[[0, 0, 0, 255], [80, 80, 80, 255], [160, 160, 160, 255], [240, 240, 240, 255]]);
        assert!(is_grey(&up) && !is_grey(&row(&[[128, 128, 255, 255]])));
        let n = relief(&up);
        assert!(n.get_pixel(1, 0)[0] < 100 && n.get_pixel(1, 0)[1] == 128, "{:?}", n.get_pixel(1, 0));
    }
}
