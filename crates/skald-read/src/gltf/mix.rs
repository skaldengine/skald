//! Bilder hinter einer Textur: eingebettet, neben der Datei oder aus den Farbkanälen anderer Bilder zusammengesetzt.
//! Unity und Godot legen Rauheit und Metall anders ab als glTF. Umgerechnet wird erst, wenn jemand das Bild braucht.
use super::{Doc, index};
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage, imageops};
use serde_json::{Value, json};
use std::path::Path;

/// Woher ein Farbkanal kommt
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Channel {
    /// Bild in `images`
    pub image: usize,
    /// 0 bis 3 für rot, grün, blau und Deckkraft
    pub from: usize,
    /// Mal so viel
    pub by: f32,
    /// Danach umgekehrt: aus Glätte wird Rauheit
    pub flip: bool,
}

impl Doc {
    /// Bild hinter einer Textur
    pub fn image(&self, texture: usize) -> Result<RgbaImage> {
        let t = self.at("textures", texture)?;
        let i = Self::behind(t).with_context(|| format!("texture {texture} names no picture"))?;
        match self.at("images", i)?["mix"].as_array() {
            Some(m) => self.mixed(m),
            None => self.plain(i),
        }
    }
    /// Nummer des Bilds hinter einer Textur. Das gewöhnliche zuerst: Es hat am wenigsten verloren
    pub(super) fn behind(t: &Value) -> Option<usize> {
        let other = |k: &str| index(&t["extensions"][k]["source"]);
        let packed = || ["EXT_texture_webp", "MSFT_texture_dds", "KHR_texture_basisu"].into_iter().find_map(other);
        index(&t["source"]).or_else(packed)
    }
    fn plain(&self, i: usize) -> Result<RgbaImage> {
        let x = self.at("images", i)?;
        if let Some(k) = index(&x["made"]) {
            return self.made.get(k).map(|m| RgbaImage::clone(m)).with_context(|| format!("picture {i} has no data"));
        }
        let dir = index(&x["folder"]).and_then(|k| self.folders.get(k)).unwrap_or(&self.dir);
        let b = match x["uri"].as_str() {
            Some(u) => self.uri(dir, u)?,
            None => self.view(index(&x["bufferView"]).with_context(|| format!("image {i} has no data"))?)?.0.to_vec(),
        };
        let name = x["uri"].as_str().filter(|u| !u.starts_with("data:")).or(x["name"].as_str()).unwrap_or_default();
        crate::picture::read(&b, name).with_context(|| match name {
            "" => format!("picture {i} cannot be read"),
            n => format!("the picture '{n}' cannot be read"),
        })
    }
    /// `m`: je Farbe ihr Kanal, ohne Angabe ist sie voll
    fn mixed(&self, m: &[Value]) -> Result<RgbaImage> {
        let mut all: Vec<(usize, RgbaImage)> = vec![];
        for i in m.iter().filter_map(|c| index(&c["image"])) {
            if !all.iter().any(|a| a.0 == i) {
                all.push((i, self.plain(i)?));
            }
        }
        let (w, h) = all.iter().fold((1, 1), |(w, h), (_, i)| (i.width().max(w), i.height().max(h)));
        for (_, i) in all.iter_mut().filter(|a| a.1.dimensions() != (w, h)) {
            *i = imageops::resize(&*i, w, h, imageops::FilterType::Triangle);
        }
        let mut out = RgbaImage::from_pixel(w, h, Rgba([255; 4]));
        for (k, c) in m.iter().enumerate().take(3) {
            let Some((_, img)) = index(&c["image"]).and_then(|i| all.iter().find(|a| a.0 == i)) else { continue };
            let from = index(&c["from"]).unwrap_or(0).min(3);
            let (by, flip) = (c["by"].as_f64().unwrap_or(1.0) as f32, c["flip"].as_bool() == Some(true));
            for (o, p) in out.pixels_mut().zip(img.pixels()) {
                let v = (p[from] as f32 * by).round().clamp(0.0, 255.0) as u8;
                o[k] = if flip { 255 - v } else { v };
            }
        }
        Ok(out)
    }
    /// Eine Textur aus einzelnen Kanälen für rot, grün und blau
    pub(crate) fn add_mix(&mut self, c: [Option<Channel>; 3]) -> usize {
        let one = |c: Option<Channel>| {
            c.map_or(json!({}), |c| json!({"image": c.image, "from": c.from, "by": c.by, "flip": c.flip}))
        };
        let i = self.add("images", json!({"mix": c.map(one)}));
        self.add("textures", json!({"source": i}))
    }
    /// Ein Bild auf der Platte. Gelesen wird es erst, wenn es jemand braucht
    pub(crate) fn add_picture(&mut self, p: &Path) -> usize {
        let dir = p.parent().unwrap_or(Path::new("")).to_path_buf();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let k = self.folders.iter().position(|f| *f == dir).unwrap_or_else(|| {
            self.folders.push(dir);
            self.folders.len() - 1
        });
        self.add("images", json!({"name": name, "uri": name.replace('%', "%25"), "folder": k}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_change_places() {
        let dir = std::env::temp_dir().join(format!("skald_mix_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Rot ist Metall, Deckkraft ist Glätte
        RgbaImage::from_pixel(2, 2, Rgba([200, 0, 0, 100])).save(dir.join("100% metal.png")).unwrap();
        RgbaImage::from_pixel(1, 1, Rgba([1, 90, 3, 255])).save(dir.join("shade.png")).unwrap();
        let mut d = Doc::fresh();
        let (a, b) = (d.add_picture(&dir.join("100% metal.png")), d.add_picture(&dir.join("shade.png")));
        let c = |image: usize, from: usize, by: f32, flip: bool| Some(Channel { image, from, by, flip });
        let t = d.add_mix([c(b, 1, 1.0, false), c(a, 3, 0.5, true), c(a, 0, 1.0, false)]);
        let i = d.image(t).unwrap();
        assert_eq!((i.dimensions(), i.get_pixel(1, 1).0), ((2, 2), [90, 205, 200, 255]));
        let t = d.add_mix([None, c(a, 0, 1.0, false), None]);
        assert_eq!((d.image(t).unwrap().get_pixel(0, 0).0, d.folders.len()), ([255, 200, 255, 255], 1));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
