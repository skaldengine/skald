//! Bilder eines Materials in Skalds Aufteilung schreiben: Farbe, Normale, Rauheit, Höhe, Ausschnitt, Leuchten.
use super::refs::{Pick, twist};
use anyhow::Result;
use glam::{Affine2, Mat2, Vec2, Vec3};
use image::{RgbaImage, imageops};
use skald_asset::make::{linear, save_png};
use skald_read::gltf::Doc;
use std::path::Path;

/// Ein Textursatz, aus dem mehrere Materialien schöpfen dürfen
#[derive(Clone)]
pub struct Set {
    pub name: String,
    /// Texturen in der Datei: Farbe, Normale, Rauheit und Metall, Verdeckung, Leuchten
    pub tex: [Option<Pick>; 5],
    pub occlusion: f32,
    /// Farbbild schneidet die Form aus: ab dieser Deckkraft ist etwas da
    pub cut: Option<f32>,
}
/// Leuchtbild: gemeinsame Farbe (heller Punkt = volle Stärke) und größter Wert.
/// Die Engine kennt nur eine Maske je Bild.
pub fn shine(img: &RgbaImage) -> (Vec3, f32) {
    let (mut sum, mut top) = (Vec3::ZERO, 0.0f32);
    for p in img.pixels() {
        let c = glowing(p);
        sum += c;
        top = top.max(c.max_element());
    }
    (sum / sum.max_element().max(1e-9) * top, top)
}
fn glowing(p: &image::Rgba<u8>) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32).to_array().map(|c| linear(c / 255.0)).into()
}

/// Rückgabe: Größe der Bilder für die Ausgabe
pub fn write_set(doc: &Doc, s: &Set, dir: &Path) -> Result<String> {
    if s.name == "plain_white"
        && ["base", "norm", "orm", "height"].iter().all(|k| dir.join(format!("plain_white_{k}.png")).exists())
    {
        return Ok("exists already".into());
    }
    let (w, h, img) = images(doc, s)?;
    let file = |k: &str| dir.join(format!("{}_{k}.png", s.name));
    let px = |k: usize, or: [u8; 3]| -> Vec<[u8; 3]> {
        img[k].as_ref().map_or(vec![or; (w * h) as usize], |i| i.pixels().map(|p| [p[0], p[1], p[2]]).collect())
    };
    let save = |k: &str, ch: u8, v: Vec<u8>| save_png(&file(k), w, h, ch, &v);
    let mut base = px(0, [255; 3]);
    if let (Some(i), Some(limit)) = (&img[0], s.cut) {
        fill(&mut base, i);
        save("alpha", 1, i.pixels().map(|p| around(p[3], limit)).collect())?;
    } else {
        // Rest eines früheren Imports
        drop(std::fs::remove_file(file("alpha")));
    }
    save("base", 3, base.concat())?;
    save("norm", 3, px(1, [128, 127, 255]).iter().flat_map(|p| [p[0], 255 - p[1], p[2]]).collect())?;
    let ao = |v: u8| (255.0 - s.occlusion * (255 - v) as f32).clamp(0.0, 255.0).round() as u8;
    save("orm", 3, px(2, [255; 3]).iter().zip(px(3, [255; 3])).flat_map(|(m, o)| [ao(o[0]), m[1], m[2]]).collect())?;
    save("height", 1, vec![128; (w * h) as usize])?;
    match &img[4] {
        Some(i) => {
            let top = shine(i).1.max(1e-9);
            save("mask", 1, i.pixels().map(|p| (glowing(p).max_element() / top * 255.0).round() as u8).collect())?;
        }
        None => drop(std::fs::remove_file(file("mask"))),
    }
    Ok(format!("{w}×{h}"))
}
/// Skald schneidet bei der Hälfte ab, die Datei bei `limit`
fn around(a: u8, limit: f32) -> u8 {
    let (a, l) = (a as f32 / 255.0, limit.clamp(0.004, 0.996));
    let v = if a < l { a / l * 0.5 } else { 0.5 + (a - l) / (1.0 - l) * 0.5 };
    // Was gerade noch da ist, darf beim Runden nicht verschwinden
    if a < l { (v * 255.0).floor() as u8 } else { (v * 255.0).ceil().max(128.0) as u8 }
}
/// Wo nichts ist, steht in vielen Bildern Schwarz. In kleinen Stufen liefe es als Rand in die Blätter hinein, also
/// kommt dort das Mittel von dem hin, was man sieht
fn fill(base: &mut [[u8; 3]], img: &RgbaImage) {
    let (mut sum, mut n) = ([0u64; 3], 0u64);
    for p in img.pixels().filter(|p| p[3] > 127) {
        (0..3).for_each(|k| sum[k] += p[k] as u64);
        n += 1;
    }
    if n > 0 {
        let mean = sum.map(|s| (s / n) as u8);
        base.iter_mut().zip(img.pixels()).filter(|(_, p)| p[3] < 8).for_each(|(b, _)| *b = mean);
    }
}
/// Bild in die Lage des Materials umrechnen: An jeder Stelle steht, was `by` dort aus dem Bild holt
fn lay(img: &RgbaImage, by: Affine2, (w, h): (u32, u32)) -> RgbaImage {
    let size = Vec2::new(img.width() as f32, img.height() as f32);
    let near = |v: f32, n: u32| v.rem_euclid(n as f32) as u32 % n;
    RgbaImage::from_fn(w, h, |x, y| {
        let at = by.transform_point2(Vec2::new((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32));
        let p = at * size - 0.5;
        let (low, t) = (p.floor(), p - p.floor());
        let of = |dx: f32, dy: f32| img.get_pixel(near(low.x + dx, img.width()), near(low.y + dy, img.height())).0;
        let (a, b, c, d) = (of(0.0, 0.0), of(1.0, 0.0), of(0.0, 1.0), of(1.0, 1.0));
        image::Rgba(std::array::from_fn(|k| {
            let row = |l: u8, r: u8| l as f32 + (r as f32 - l as f32) * t.x;
            let (up, down) = (row(a[k], b[k]), row(c[k], d[k]));
            (up + (down - up) * t.y).round() as u8
        }))
    })
}
/// Die Richtungen einer Normalmap gelten in der Lage ihres Bilds. Liegt es im Material gedreht, drehen sie sich zurück
fn turn(mut img: RgbaImage, by: Option<Mat2>) -> RgbaImage {
    let Some(back) = by.map(|m| m.transpose()) else { return img };
    for p in img.pixels_mut() {
        // Grün zählt nach oben, das Bild nach unten
        let v = back * Vec2::new(p[0] as f32 - 128.0, 128.0 - p[1] as f32);
        let of = |x: f32| (128.0 + x).round().clamp(0.0, 255.0) as u8;
        (p[0], p[1]) = (of(v.x), of(-v.y));
    }
    img
}
/// Mehr als 4096 legt kein Satz ab. Fünf Bilder in voller Größe belegten sonst mehrere Gigabyte zugleich
fn small(i: RgbaImage) -> RgbaImage {
    let (w, h) = i.dimensions();
    let k = w.max(h).div_ceil(4096);
    if k < 2 { i } else { imageops::thumbnail(&i, (w / k).max(1), (h / k).max(1)) }
}
/// Bilder laden und auf eine gemeinsame Zweierpotenz bringen
fn images(doc: &Doc, s: &Set) -> Result<(u32, u32, [Option<RgbaImage>; 5])> {
    let mut img = [const { None }; 5];
    let mut size = Vec2::ONE;
    for (o, t) in img.iter_mut().zip(s.tex) {
        let Some(t) = t else { continue };
        let i = match doc.image(t.tex) {
            Ok(i) => i,
            Err(e) => {
                println!("  Note: {e:#}. Material '{}' comes without it", s.name);
                continue;
            }
        };
        // Ein Bild mit feinerer Teilung braucht mehr Platz, sonst verschwimmt es
        let finer = t.by.map_or(Vec2::ONE, |b| Vec2::new(b.matrix2.x_axis.length(), b.matrix2.y_axis.length()));
        size = size.max(Vec2::new(i.width() as f32, i.height() as f32) * finer.max(Vec2::ONE));
        *o = Some(small(i));
    }
    let near = |x: u32| {
        let up = x.next_power_of_two();
        (if up - x > x - up / 2 { up / 2 } else { up }).clamp(16, 4096)
    };
    let (w, h) = (near(size.x.min(4096.0) as u32), near(size.y.min(4096.0) as u32));
    for (k, (o, t)) in img.iter_mut().zip(s.tex).enumerate() {
        *o = o.take().map(|i: RgbaImage| match t.and_then(|t| t.by) {
            Some(by) if k == 1 => turn(lay(&i, by, (w, h)), twist(&by)),
            Some(by) => lay(&i, by, (w, h)),
            None if i.dimensions() == (w, h) => i,
            None => imageops::resize(&i, w, h, imageops::FilterType::Triangle),
        });
    }
    Ok((w, h, img))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_edge_of_a_leaf_stays_where_it_was() {
        assert_eq!((around(0, 0.2), around(255, 0.2)), (0, 255));
        assert!(around(50, 0.2) < 128 && around(52, 0.2) >= 128);
        assert!(around(254, 0.99) >= 128 && around(250, 0.99) < 128);
    }
    #[test]
    fn invisible_black_does_not_bleed() {
        let img = RgbaImage::from_fn(4, 1, |x, _| image::Rgba(if x < 2 { [0, 0, 0, 0] } else { [40, 200, 60, 255] }));
        let mut base: Vec<[u8; 3]> = img.pixels().map(|p| [p[0], p[1], p[2]]).collect();
        fill(&mut base, &img);
        assert_eq!(base, [[40, 200, 60]; 4]);
    }
    #[test]
    fn a_turned_normal_map_still_points_the_same_way() {
        // Nach rechts im Bild ist im Material nach unten
        let by = Affine2::from_mat2(Mat2::from_cols(Vec2::new(0.0, -2.0), Vec2::new(2.0, 0.0)));
        let img = |r, g| RgbaImage::from_pixel(1, 1, image::Rgba([r, g, 128, 255]));
        assert_eq!(turn(img(255, 128), twist(&by)), img(128, 1));
        assert_eq!(turn(img(128, 255), twist(&by)), img(255, 128));
        let mirror = Affine2::from_scale(Vec2::new(-1.0, 1.0));
        assert_eq!(turn(img(228, 100), twist(&mirror)), img(28, 100));
        assert!(twist(&Affine2::from_scale(Vec2::new(3.0, 2.0))).is_none());
    }
    #[test]
    fn a_finer_picture_repeats_in_a_coarse_one() {
        let img = RgbaImage::from_fn(2, 1, |x, _| image::Rgba([if x == 0 { 0 } else { 255 }; 4]));
        let by = Affine2::from_scale(Vec2::new(2.0, 1.0));
        let out = lay(&img, by, (4, 1));
        assert_eq!(out.pixels().map(|p| p[0]).collect::<Vec<_>>(), [0, 255, 0, 255]);
    }
}
