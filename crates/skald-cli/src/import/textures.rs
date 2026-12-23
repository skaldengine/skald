//! Bilder eines Materials in Skalds Aufteilung schreiben: Farbe, Normale, Rauheit, Höhe, Ausschnitt, Leuchten.
use anyhow::Result;
use glam::Vec3;
use image::{RgbaImage, imageops};
use skald_asset::make::{linear, save_png};
use skald_read::gltf::Doc;
use std::path::Path;

/// Ein Textursatz, aus dem mehrere Materialien schöpfen dürfen
pub struct Set {
    pub name: String,
    /// Texturen in der Datei: Farbe, Normale, Rauheit und Metall, Verdeckung, Leuchten
    pub tex: [Option<usize>; 5],
    pub occlusion: f32,
    /// Farbbild trägt Deckkraft
    pub cut: bool,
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
    save("base", 3, px(0, [255; 3]).concat())?;
    save("norm", 3, px(1, [128, 127, 255]).iter().flat_map(|p| [p[0], 255 - p[1], p[2]]).collect())?;
    let ao = |v: u8| (255.0 - s.occlusion * (255 - v) as f32).clamp(0.0, 255.0).round() as u8;
    save("orm", 3, px(2, [255; 3]).iter().zip(px(3, [255; 3])).flat_map(|(m, o)| [ao(o[0]), m[1], m[2]]).collect())?;
    save("height", 1, vec![128; (w * h) as usize])?;
    match &img[0] {
        Some(i) if s.cut => save("alpha", 1, i.pixels().map(|p| p[3]).collect())?,
        // Rest eines früheren Imports
        _ => drop(std::fs::remove_file(file("alpha"))),
    }
    match &img[4] {
        Some(i) => {
            let top = shine(i).1.max(1e-9);
            save("mask", 1, i.pixels().map(|p| (glowing(p).max_element() / top * 255.0).round() as u8).collect())?;
        }
        None => drop(std::fs::remove_file(file("mask"))),
    }
    Ok(format!("{w}×{h}"))
}
/// Bilder laden und auf eine gemeinsame Zweierpotenz bringen
fn images(doc: &Doc, s: &Set) -> Result<(u32, u32, [Option<RgbaImage>; 5])> {
    let mut img = [const { None }; 5];
    for (o, t) in img.iter_mut().zip(s.tex) {
        *o = t.map(|t| doc.image(t)).transpose()?;
    }
    let near = |x: u32| {
        let up = x.next_power_of_two();
        (if up - x > x - up / 2 { up / 2 } else { up }).clamp(16, 4096)
    };
    let (w, h) = img.iter().flatten().fold((1, 1), |(w, h), i: &RgbaImage| (w.max(i.width()), h.max(i.height())));
    let (w, h) = (near(w), near(h));
    let img = img.map(|i: Option<RgbaImage>| {
        i.map(|i| if i.dimensions() == (w, h) { i } else { imageops::resize(&i, w, h, imageops::FilterType::Triangle) })
    });
    Ok((w, h, img))
}
