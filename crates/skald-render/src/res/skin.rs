//! `skin` eines Materials: feines Relief, Blut und Schweiß auf der Haut. Gerechnet wird es in
//! `shaders/material_skin.slang`.
use crate::gpu_types::GlassGpu;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SkinDesc {
    /// Tiefe der Poren und ihr Abstand in Metern
    pub pores: f32,
    pub pore_size: f32,
    /// Feine Furchen, die sich zwischen ihnen kreuzen
    pub lines: f32,
    /// Ungleich durchblutet
    pub mottle: f32,
    /// Talg: glänzt fleckig
    pub oil: f32,
    /// Schweiß, der immer da ist
    pub sweat: f32,
}
impl Default for SkinDesc {
    fn default() -> Self {
        Self { pores: 0.5, pore_size: 0.0009, lines: 0.35, mottle: 0.35, oil: 0.25, sweat: 0.0 }
    }
}

/// Haut ist kein Glas: Die Werte stehen in dessen Zeile, neben den Kugeln aus `groom`. `skin_of` in
/// shaders/material_skin.slang liest sie so
pub(super) fn add(name: &str, s: &SkinDesc, row: &mut GlassGpu) -> Result<()> {
    for (key, v) in [("pores", s.pores), ("lines", s.lines), ("mottle", s.mottle), ("oil", s.oil), ("sweat", s.sweat)] {
        ensure!((0.0..=1.0).contains(&v), "Material '{name}': skin.{key} must be between 0 and 1, it is {v}");
    }
    ensure!(
        (1e-4..=0.02).contains(&s.pore_size),
        "Material '{name}': skin.pore_size is in metres and must be between 0.0001 and 0.02, it is {}",
        s.pore_size
    );
    row.absorb = [s.pores, s.pore_size, s.lines];
    row.flow = [s.mottle, s.oil, s.sweat];
    row.ragged = 1.0;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GroomDesc, SpotDesc, res::groom};
    #[test]
    fn skin_and_hair_share_a_row() {
        let spots = vec![SpotDesc { at: [0.0, 1.7, 0.1], size: 0.12, soft: 0.02, cut: false }; 4];
        let mut row = groom::spots(&GroomDesc { spots, ..Default::default() });
        let before = row;
        add("face", &SkinDesc::default(), &mut row).unwrap();
        assert_eq!((row.rim, row.distort, row.haze_color), (before.rim, before.distort, before.haze_color));
        assert_eq!((row.absorb[1], row.ragged, row.kind), (0.0009, 1.0, 0));
        assert_eq!((before.absorb, before.flow, before.ragged), ([0.0; 3], [0.0; 3], 0.0));
    }
    #[test]
    fn wrong_values_are_named() {
        let wrong = |s: SkinDesc| {
            let mut row = groom::spots(&GroomDesc::default());
            add("face", &s, &mut row).unwrap_err().to_string()
        };
        assert!(wrong(SkinDesc { pores: 3.0, ..Default::default() }).contains("skin.pores"));
        assert!(wrong(SkinDesc { pore_size: 0.9, ..Default::default() }).contains("metres"));
    }
}
