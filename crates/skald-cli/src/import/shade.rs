//! Verdeckung (AO), deren Bild eigene UV hat. Ein Material in Skald hat nur einen UV-Satz, also wandert das, was im
//! Bild steht, in die Ecken des Netzes. Feine Schatten gehen dabei verloren, die großen bleiben.
use super::{
    fields::Fields,
    refs::{Way, pick, textures},
};
use anyhow::Result;
use glam::Vec2;
use image::{RgbaImage, imageops};
use serde_json::Value;
use skald_read::gltf::{Doc, float, index};
use std::collections::{BTreeSet, HashMap};

/// Kante, auf die ein Bild vorher schrumpft. Zwischen zwei Ecken liegt ohnehin mehr
const EDGE: u32 = 1024;
/// Stellen nahe einer Ecke, als Anteile der drei Ecken. Genau auf der Ecke liegt oft schon der Rand der Insel
const NEAR: [[f32; 3]; 4] = [[0.8, 0.1, 0.1], [0.6, 0.2, 0.2], [0.6, 0.35, 0.05], [0.6, 0.05, 0.35]];

/// Bilder, die schon gelesen sind. `None`: es ließ sich nicht lesen
#[derive(Default)]
pub struct Shade(HashMap<usize, Option<RgbaImage>>);

impl Shade {
    /// `src`: Material, `way`: UV, nach denen es sich richtet, `color`: Masken je Ecke, in der ersten steht Verdeckung
    pub fn paint(
        &mut self,
        (doc, src, way): (&Doc, &Value, &Way),
        f: &Fields,
        idx: &[u32],
        color: &mut [[u8; 4]],
        notes: &mut BTreeSet<String>,
    ) -> Result<()> {
        let t = textures(src)[3];
        // Passt es zu den anderen Bildern, steht es bei ihnen
        let Some(tex) = index(&t["index"]).filter(|_| pick(t, way).is_none()) else { return Ok(()) };
        let own = Way::of(t);
        let Some(uv) = f.read(&format!("TEXCOORD_{}", own.set))? else { return Ok(()) };
        let img = self.0.entry(tex).or_insert_with(|| doc.image(tex).ok().map(small));
        let name = src["name"].as_str().unwrap_or("without a name");
        let Some(img) = img else {
            notes.insert(format!("Material '{name}': its occlusion picture cannot be read and is left out"));
            return Ok(());
        };
        let strength = float(&t["strength"], 1.0).clamp(0.0, 1.0);
        let mut sum = vec![(0.0f32, 0u32); f.n];
        for c in idx.chunks_exact(3) {
            let at = [0, 1, 2].map(|k| own.by.transform_point2(uv.vec(c[k] as usize).truncate()));
            for k in 0..3 {
                let s = &mut sum[c[k] as usize];
                for w in NEAR {
                    let p = at[k] * w[0] + at[(k + 1) % 3] * w[1] + at[(k + 2) % 3] * w[2];
                    s.0 += red(img, p);
                    s.1 += 1;
                }
            }
        }
        for (c, (v, n)) in color.iter_mut().zip(sum).filter(|s| s.1.1 > 0) {
            let light = 1.0 - strength * (1.0 - v / n as f32);
            c[0] = (c[0] as f32 * light).round() as u8;
        }
        notes.insert(format!(
            "The occlusion of material '{name}' has UVs of its own. It is kept at the corners of the mesh, without its \
             fine shadows"
        ));
        Ok(())
    }
}
/// Rot an einer Stelle, 0..1. Das Bild wiederholt sich
fn red(img: &RgbaImage, at: Vec2) -> f32 {
    let near = |v: f32, n: u32| (v.rem_euclid(1.0) * n as f32) as u32 % n;
    img.get_pixel(near(at.x, img.width()), near(at.y, img.height()))[0] as f32 / 255.0
}
fn small(i: RgbaImage) -> RgbaImage {
    let (w, h) = i.dimensions();
    let k = w.max(h).div_ceil(EDGE);
    if k < 2 { i } else { imageops::thumbnail(&i, (w / k).max(1), (h / k).max(1)) }
}
