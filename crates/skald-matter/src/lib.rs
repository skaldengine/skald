//! Vorrat an Oberflächen aus Rechenregeln: Ziegel, Asphalt, Rost, Leder und vieles mehr, ohne Vorlagen, ohne Lizenzen.
//! `skald material new wall --like brick` schreibt eine davon als gewöhnlichen Textursatz ins Spiel. Jede Regel steht in
//! einer Datei nach Themen und nimmt nur ein [`Look`]: gleicher Wunsch, gleiches Bild, auf jedem Rechner. `stock` ist die
//! Liste, `age` legt über jede Form, was sie erlebt hat.
mod age;
mod bare;
mod cloth;
mod coat;
mod facade;
mod field;
mod floor;
mod grid;
mod ground;
mod metal;
mod plain;
mod roof;
mod sheet;
mod stock;
mod stone;
mod tech;
mod tile;
mod timber;
mod wall;
mod weave;
mod wild;
mod wood;

pub use sheet::sheet;
pub use skald_asset::make::Surface;
pub use stock::{ALL, Preset, find};

use glam::Vec3;
use skald_asset::make::Tile;

/// Was der Besteller wünscht
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Kante des Bildes in Punkten
    pub px: usize,
    pub seed: u32,
    /// Abnutzung: 0 = neu, 1 = am Ende
    pub wear: f32,
    /// Hauptfarbe, linear. Ohne Angabe die übliche
    pub color: Option<Vec3>,
}
impl Default for Look {
    fn default() -> Self {
        Self { px: 1024, seed: 1, wear: 0.4, color: None }
    }
}
impl Look {
    fn tile(&self, k: u32) -> Tile {
        Tile(self.seed.wrapping_mul(97).wrapping_add(k))
    }
    fn tone(&self, r: f32, g: f32, b: f32) -> Vec3 {
        self.color.unwrap_or(Vec3::new(r, g, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_surface_is_sane() {
        for (i, p) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|q| q.name != p.name), "{} exists twice", p.name);
            for wear in [0.0, 1.0] {
                let s = p.surface(&Look { px: 48, wear, ..Default::default() });
                assert!(s.size > 0.0 && s.depth >= 0.0 && s.px.len() == 48 * 48, "{}", p.name);
                for t in &s.px {
                    let ok = t.col.is_finite() && t.h.is_finite() && t.rough.is_finite() && t.metal.is_finite();
                    assert!(ok, "{} has a value that is not a number", p.name);
                    assert!(t.col.max_element() < 1.3 && t.col.min_element() > -0.1, "{}: colour {}", p.name, t.col);
                }
            }
        }
    }
    /// Links und rechts, oben und unten müssen aneinander passen: Der Sprung über den Rand ist nicht größer als der an
    /// der stärksten Linie im Bild. Fugen und Stufen dürfen auf dem Rand liegen, neue Kanten nicht
    #[test]
    fn every_surface_tiles() {
        for p in ALL {
            let n = 256;
            let s = p.surface(&Look { px: n, ..Default::default() });
            let step = |a: usize, b: usize| (s.px[a].col - s.px[b].col).length() + (s.px[a].h - s.px[b].h).abs() * 0.3;
            let next = |i: usize| (i + 1) % n;
            // Summe aller Sprünge von einer Spalte (Zeile) zur nächsten, die letzte ist die über den Rand
            let across: Vec<f32> = (0..n).map(|x| (0..n).map(|y| step(y * n + x, y * n + next(x))).sum()).collect();
            let down: Vec<f32> = (0..n).map(|y| (0..n).map(|x| step(y * n + x, next(y) * n + x)).sum()).collect();
            for (way, v) in [("left to right", across), ("top to bottom", down)] {
                let most = v[..n - 1].iter().cloned().fold(0.0, f32::max);
                assert!(v[n - 1] < most * 1.3 + 1.0, "{} {way}: {} at the seam, {most} inside", p.name, v[n - 1]);
            }
        }
    }
    /// Wer in der Anleitung sucht, muss alles finden
    #[test]
    fn every_surface_is_documented() {
        let page = include_str!("../../../docs/en/materials.md");
        let missing: Vec<_> = ALL.iter().map(|p| p.name).filter(|n| !page.contains(&format!("`{n}`"))).collect();
        assert!(missing.is_empty(), "docs/en/materials.md does not name {missing:?}");
    }
    #[test]
    fn same_wish_same_picture() {
        let make = |seed| find("rubble").unwrap().surface(&Look { px: 32, seed, ..Default::default() });
        let sum = |s: Surface| s.px.iter().map(|t| t.h + t.col.x).sum::<f32>();
        assert_eq!(sum(make(4)), sum(make(4)));
        assert_ne!(sum(make(4)), sum(make(5)));
    }
}
