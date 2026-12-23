//! `paint` eines Materials: Autolack, ein Grundlack mit Metallflocken unter glattem Klarlack. Wie er leuchtet, steht in
//! `shaders/material_paint.slang` und `shaders/composite_paint.slang`.
use crate::gpu_types::PaintGpu;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PaintDesc {
    /// Farbe des Grundlacks, multipliziert die der Lage `a`
    pub color: [f32; 3],
    /// Anteil, der wie Metall glänzt: 0 = Unilack
    pub metal: f32,
    /// Rauheit des Grundlacks
    pub rough: f32,
    /// Wie deutlich einzelne Flocken blitzen, und ihre Größe in Metern
    pub flakes: f32,
    pub flake_size: f32,
    /// Farbe im Streifblick. Ohne Angabe wird Metallic dort dunkler
    pub flip: Option<[f32; 3]>,
    /// Rauheit des Klarlacks: 0.03 poliert, 0.4 matte Folie
    pub coat_rough: f32,
    /// Orangenhaut: feine Wellen im Spiegelbild
    pub peel: f32,
}
impl Default for PaintDesc {
    fn default() -> Self {
        Self {
            color: [0.5; 3],
            metal: 0.75,
            rough: 0.42,
            flakes: 0.5,
            flake_size: 0.0012,
            flip: None,
            coat_rough: 0.03,
            peel: 0.3,
        }
    }
}

pub(super) fn row(name: &str, p: &PaintDesc) -> Result<PaintGpu> {
    for (key, v) in
        [("metal", p.metal), ("rough", p.rough), ("flakes", p.flakes), ("coat_rough", p.coat_rough), ("peel", p.peel)]
    {
        ensure!((0.0..=1.0).contains(&v), "Material '{name}': paint.{key} must be between 0 and 1, it is {v}");
    }
    ensure!(
        p.flake_size >= 1e-4 && p.flake_size < 0.1,
        "Material '{name}': paint.flake_size is in metres and must be between 0.0001 and 0.1, it is {}",
        p.flake_size
    );
    let flip = match p.flip {
        Some(f) => [0, 1, 2].map(|i| (f[i] / p.color[i].max(0.004)).min(60.0)),
        None => [1.0 - 0.45 * p.metal; 3],
    };
    Ok(PaintGpu {
        flip,
        metal: p.metal,
        rough: p.rough,
        coat_rough: p.coat_rough,
        flakes: p.flakes,
        flake_size: p.flake_size,
        peel: p.peel,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metallic_darkens_at_the_edge_and_solid_does_not() {
        let edge = |metal| row("x", &PaintDesc { metal, ..Default::default() }).unwrap().flip[0];
        assert!(edge(1.0) < 0.6 && edge(0.0) == 1.0);
    }
    #[test]
    fn flip_is_the_colour_at_the_edge() {
        let p = PaintDesc { color: [0.2, 0.1, 0.0], flip: Some([0.1, 0.3, 0.0]), ..Default::default() };
        let g = row("x", &p).unwrap();
        assert!((g.flip[0] - 0.5).abs() < 1e-5 && (g.flip[1] - 3.0).abs() < 1e-5 && g.flip[2] == 0.0);
    }
    #[test]
    fn wrong_values_are_named() {
        let e = row("red", &PaintDesc { flake_size: 1.2, ..Default::default() }).unwrap_err().to_string();
        assert!(e.contains("red") && e.contains("flake_size"));
        assert!(row("red", &PaintDesc { metal: 2.0, ..Default::default() }).is_err());
    }
}
