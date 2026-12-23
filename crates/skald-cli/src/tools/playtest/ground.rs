//! Karte einer Szene von oben, als Hintergrund für die Wärmebilder: Höhe als Helligkeit, beleuchtet von links oben.
use anyhow::Result;
use skald_core::{assets::Assets, script::Game};
use std::path::Path;

const SIDE: usize = 420;

/// Schreibt das Bild und gibt den Ausschnitt zurück: links, oben (kleinstes x und z), Kante in Metern
pub fn draw(a: &Assets, scene: &str, around: &[[i32; 3]], field: f32, to: &Path) -> Result<[f32; 3]> {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for s in around {
        for k in 0..2 {
            lo[k] = lo[k].min(s[k] as f32 * field);
            hi[k] = hi[k].max((s[k] + 1) as f32 * field);
        }
    }
    let edge = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(8.0) * 1.12;
    let left = [0, 1].map(|k| (lo[k] + hi[k] - edge) * 0.5);
    let mut w = Game::world(a, scene)?;
    // Ein Schritt, damit alle festen Körper stehen
    w.begin(crate::engine::idle());
    w.step();
    // Dächer und Felsüberhänge verdecken nicht, was darunter liegt: gesucht wird ab Kopfhöhe über dem Boden
    let top = |i: usize, j: usize| {
        let (x, z) = (left[0] + (i as f32 + 0.5) / SIDE as f32 * edge, left[1] + (j as f32 + 0.5) / SIDE as f32 * edge);
        w.below(x, z, w.ground(x, z) + 14.0).y
    };
    let y: Vec<f32> = (0..SIDE * SIDE).map(|k| top(k % SIDE, k / SIDE)).collect();
    let step = edge / SIDE as f32;
    let px: Vec<u8> = (0..SIDE * SIDE)
        .flat_map(|k| {
            let (i, j) = (k % SIDE, k / SIDE);
            let (dx, dz) = (y[k] - y[k - i.min(1)], y[k] - y[k - if j > 0 { SIDE } else { 0 }]);
            let l = (0.42 + (dx + dz) / step * 0.22).clamp(0.06, 0.95);
            [l * 0.86, l * 0.92, l].map(|v| (v * 235.0) as u8)
        })
        .collect();
    image::save_buffer(to, &px, SIDE as u32, SIDE as u32, image::ExtendedColorType::Rgb8)?;
    Ok([left[0], left[1], edge])
}
