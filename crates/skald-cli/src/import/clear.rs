//! Durchsichtiges. glTF kennt dafür Deckkraft und Lichtdurchlass, Skald Ausschnitt, Glas und Schleier. Was von den
//! dreien gemeint ist, sagen das Bild und die übrigen Werte.
use super::{
    convert::Import,
    material::{Base, list, num},
    refs::textures,
};
use anyhow::Result;
use glam::Vec3;
use image::RgbaImage;
use serde_json::Value;
use skald_read::gltf::{Doc, float, floats, index};

pub enum Clear {
    /// Lässt nichts durch
    Solid,
    /// Das Farbbild schneidet die Form aus, da ist etwas ab dieser Deckkraft im Bild
    Cut(f32),
    Glass(Glass),
    /// Deckkraft
    Veil(f32),
}
pub struct Glass {
    /// Was es von weißem Licht übrig lässt, und ohne die Grundfarbe, wenn die schon in einer Lage steckt
    pub color: Vec3,
    pub inner: Vec3,
    /// Schlüssel und Werte außer der Farbe
    pub keys: String,
}
/// Dicke einer Scheibe, von der die Datei nur sagt, dass sie dünn ist, in Metern
const SHEET: f32 = 0.004;

pub fn clear(doc: &Doc, src: &Value, b: &Base, name: &str, i: &mut Import) -> Result<Clear> {
    if let Some(g) = transmission(doc, src, b, i.scale)? {
        return Ok(Clear::Glass(g));
    }
    let mode = src["alphaMode"].as_str().unwrap_or("OPAQUE");
    if mode != "MASK" && mode != "BLEND" {
        return Ok(Clear::Solid);
    }
    // Ein kaputtes Bild zählt wie keines. Dass es fehlt, sagt `textures.rs`
    let img = index(&textures(src)[0]["index"]).and_then(|t| doc.image(t).ok());
    let seen = img.map_or(Seen::FULL, |i| Seen::of(&i));
    if mode == "MASK" {
        let limit = float(&src["alphaCutoff"], 0.5) / b.alpha.max(1e-3);
        if seen.high < limit {
            i.notes.insert(format!("Material '{name}' is cut away completely in the file, Skald draws it"));
        }
        return Ok(if seen.low >= limit || seen.high < limit { Clear::Solid } else { Clear::Cut(limit) });
    }
    if seen.high - seen.low < 0.08 {
        let k = seen.high * b.alpha;
        return Ok(match k {
            k if k > 0.97 => Clear::Solid,
            // Glatt und kein Metall: so bestellt man in anderen Programmen eine Scheibe
            k if b.metal < 0.5 && b.rough <= 0.4 => Clear::Glass(tinted(b, k)),
            k => Clear::Veil(k),
        });
    }
    if seen.between < 0.35 {
        return Ok(Clear::Cut(0.5));
    }
    i.notes.insert(format!(
        "Material '{name}': its transparency varies from place to place, Skald gives the whole surface the average"
    ));
    Ok(Clear::Veil(seen.mean * b.alpha))
}

/// Was die Deckkraft eines Bilds verrät, alles 0..1
struct Seen {
    low: f32,
    high: f32,
    /// Mittel dort, wo überhaupt etwas ist
    mean: f32,
    /// Anteil der Bildpunkte, die weder da noch weg sind, unter denen, wo etwas ist
    between: f32,
}
impl Seen {
    const FULL: Self = Self { low: 1.0, high: 1.0, mean: 1.0, between: 0.0 };
    fn of(img: &RgbaImage) -> Self {
        let mut count = [0u64; 256];
        img.pixels().for_each(|p| count[p[3] as usize] += 1);
        let sum = |from: usize, to: usize| count[from..to].iter().sum::<u64>() as f32;
        // Einzelne Ausreißer an Kanten zählen nicht
        let few = sum(0, 256) * 0.002;
        let rank = |mut it: Box<dyn Iterator<Item = usize>>| {
            let mut n = 0.0;
            it.find(|k| {
                n += count[*k] as f32;
                n > few
            })
        };
        let there = sum(13, 256).max(1.0);
        Self {
            low: rank(Box::new(0..256)).unwrap_or(255) as f32 / 255.0,
            high: rank(Box::new((0..256).rev())).unwrap_or(255) as f32 / 255.0,
            mean: (13..256).map(|k| k as f32 * count[k] as f32).sum::<f32>() / there / 255.0,
            between: sum(26, 230) / there,
        }
    }
}

/// Farbige Scheibe aus einer Deckkraft: So viel, wie sie verdeckt, färbt sie auch
fn tinted(b: &Base, k: f32) -> Glass {
    let mut keys = format!("thin = {SHEET}");
    if b.rough > 0.02 {
        keys += &format!(", rough = {}", num(b.rough));
    }
    Glass { color: Vec3::ONE.lerp(b.color, k), inner: Vec3::ONE, keys }
}

/// KHR_materials_transmission mit allem, was dazugehört
fn transmission(doc: &Doc, src: &Value, b: &Base, scale: f32) -> Result<Option<Glass>> {
    let ext = &src["extensions"];
    let through = float(&ext["KHR_materials_transmission"]["transmissionFactor"], 0.0).clamp(0.0, 1.0);
    if through < 0.05 {
        return Ok(None);
    }
    let v = &ext["KHR_materials_volume"];
    let thick = float(&v["thicknessFactor"], 0.0) * scale;
    let mut inner = Vec3::ONE;
    let mut keys = if thick > 1e-4 && thick < 1e4 {
        let far = float(&v["attenuationDistance"], f32::INFINITY) * scale;
        let left = Vec3::from(floats::<3>(&v["attenuationColor"], [1.0; 3])).clamp(Vec3::splat(1e-4), Vec3::ONE);
        // Skald kennt eine Farbe nach einer Strecke. Als Strecke gilt die Dicke, dann passt auch die Oberfläche hinein
        inner = left.powf(if far > 0.0 { (thick / far).min(100.0) } else { 0.0 });
        format!("depth = {}", num(thick.max(1e-3)))
    } else {
        format!("thin = {SHEET}")
    };
    let ior = float(&ext["KHR_materials_ior"]["ior"], 1.5);
    if (ior - 1.5).abs() > 1e-3 {
        // 0 steht in glTF für unendlich
        keys += &format!(", ior = {}", num(if ior == 0.0 { 3.9 } else { ior.clamp(1.0, 3.9) }));
    }
    let rough = (b.rough * mean(doc, src)?.y).clamp(0.0, 1.0);
    if rough > 0.02 {
        keys += &format!(", rough = {}", num(rough));
    }
    let split = float(&ext["KHR_materials_dispersion"]["dispersion"], 0.0) * (ior - 1.0) / 20.0;
    if split > 1e-3 {
        keys += &format!(", dispersion = {}", num(split.min(0.2)));
    }
    if through < 0.95 {
        keys += &format!(", haze = {}, haze_color = {}", num(1.0 - through), list(&b.color.to_array()));
    }
    Ok(Some(Glass { color: b.color * inner, inner, keys }))
}

/// Mittel des Bilds für Rauheit (y) und Metall (z), 1 ohne Bild
pub fn mean(doc: &Doc, src: &Value) -> Result<Vec3> {
    let img = index(&textures(src)[2]["index"]).and_then(|t| doc.image(t).ok());
    let Some(img) = img else { return Ok(Vec3::ONE) };
    let sum = img.pixels().fold([0u64; 3], |s, p| [0, 1, 2].map(|k| s[k] + p[k] as u64));
    Ok(Vec3::from(sum.map(|s| s as f32)) / (img.width() as f32 * img.height() as f32 * 255.0).max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn picture(alpha: impl Fn(u32) -> u8) -> Seen {
        Seen::of(&RgbaImage::from_fn(100, 10, |x, _| image::Rgba([9, 9, 9, alpha(x)])))
    }
    #[test]
    fn pictures_tell_what_their_opacity_means() {
        let leaf = picture(|x| if x < 50 { 0 } else { 255 });
        assert!(leaf.low == 0.0 && leaf.high == 1.0 && leaf.between == 0.0 && leaf.mean == 1.0);
        let smoke = picture(|x| (x * 2) as u8);
        assert!(smoke.between > 0.9 && smoke.mean < 0.6, "{} {}", smoke.between, smoke.mean);
        let even = picture(|_| 128);
        assert!(even.high - even.low < 1e-6 && (even.mean - 0.5).abs() < 0.01);
    }
}
