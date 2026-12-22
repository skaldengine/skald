//! Grundtexturen, die der Renderer immer braucht, falls ein Spiel keine eigenen mitbringt.
use super::{
    moss::moss,
    noise::{Tile, st},
    surface::{Surface, Texel, mix},
};
use anyhow::Result;
use glam::Vec3;
use std::path::Path;

/// Schnee, den der Renderer immer braucht, und Moos für Materialien mit `moss`. Gleichnamige Bilder im Spiel gehen vor.
pub const BASIC: [&str; 3] = ["snow_fresh", "snow_packed", "moss"];

pub fn basic_set(dir: &Path, name: &str) -> Result<bool> {
    let v = Vec3::new;
    match name {
        "snow_fresh" => {
            let t = Tile(1);
            Surface::new(1024, 2.0, 0.055, |p| {
                let (big, clump) = (t.fbm(p, [3; 2], 4, 0.5, 1), t.billow(p, [24; 2], 4, 0.55, 3));
                let (c, _, id) = t.cells(p, 260, 4);
                let grain = (1.0 - c * 1.5).max(0.0) * (0.4 + 0.6 * id);
                let pits = st(0.18, 0.5, t.fbm(p, [60; 2], 3, 0.55, 7));
                let col = mix(
                    mix(v(0.80, 0.86, 0.94), v(0.93, 0.95, 0.98), 0.5 + 0.5 * clump + 0.3 * big),
                    v(0.70, 0.79, 0.90),
                    0.45 * pits,
                );
                let h = 0.55 * big + 0.28 * t.billow(p, [5, 9], 4, 0.45, 2) + 0.2 * clump + 0.055 * grain - 0.06 * pits;
                Texel {
                    mask: if id > 0.93 { grain } else { 0.0 },
                    ..Texel::new(mix(col, v(0.97, 0.98, 1.0), 0.4 * grain), h, 0.62 - 0.1 * grain)
                }
            })
        }
        "moss" => {
            let t = Tile(5);
            Surface::new(2048, 0.55, 0.034, |p| moss(t, p))
        }
        "snow_packed" => {
            let t = Tile(2);
            Surface::new(1024, 1.5, 0.05, |p| {
                let q = t.warp(p, 5, 0.05, 0);
                let (c, _, id) = t.cells(q, 9, 1);
                let dent = st(0.75, 0.15, c) * (0.35 + 0.65 * id);
                let chunk = t.billow(q, [16; 2], 5, 0.58, 3);
                let ice = st(0.05, 0.35, t.fbm(p, [5; 2], 5, 0.6, 12)) * dent;
                let h = 0.55 * t.fbm(p, [6; 2], 4, 0.52, 3) - 0.42 * dent + 0.26 * chunk;
                let col = mix(
                    mix(v(0.66, 0.75, 0.86), v(0.89, 0.93, 0.97), 0.6 + h + 0.25 * chunk),
                    v(0.50, 0.63, 0.76),
                    ice * 0.5,
                );
                Texel::new(col, h, 0.62 - 0.3 * ice)
            })
        }
        _ => return Ok(false),
    }
    .save(dir, name)?;
    Ok(true)
}
