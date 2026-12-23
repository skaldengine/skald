//! `glass` und `veil` eines Materials: was Licht hindurchlässt. Glas bricht, ein Schleier überblendet nur.
use crate::gpu_types::GlassGpu;
use anyhow::{Result, ensure};
use bytemuck::Zeroable;
use serde::{Deserialize, Serialize};

/// Glas, Eis, Kristall, Bernstein, Flüssigkeit in einer Flasche
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct GlassDesc {
    /// Was von weißem Licht nach `depth` Metern übrig ist
    pub color: [f32; 3],
    pub depth: f32,
    /// Brechzahl: Wasser 1.33, Glas 1.5, Diamant 2.4
    pub ior: f32,
    /// Dicke einer Scheibe in Metern. 0 = das Netz ist ein geschlossener Körper
    pub thin: f32,
    /// Milchglas, 0 = klar
    pub rough: f32,
    /// Farbzerlegung, 0.02 = Bleikristall, 0.05 = Diamant
    pub dispersion: f32,
    /// Trübung: Anteil des Lichts, der nach `depth` Metern gestreut ist, und in welcher Farbe
    pub haze: f32,
    pub haze_color: [f32; 3],
    /// Staub und Fingerabdrücke, Kratzer
    pub dirt: f32,
    pub scratches: f32,
    /// Risse und Blasen im Inneren
    pub flaws: f32,
    /// Größe der Risse in Metern
    pub flaw_size: f32,
    /// Unebenheit der Oberfläche: altes Fensterglas, geschmolzenes Eis
    pub wavy: f32,
    pub wave_size: f32,
    /// So viele Grenzflächen verfolgt ein Blick höchstens
    pub bounces: u32,
}
impl Default for GlassDesc {
    fn default() -> Self {
        Self {
            color: [1.0; 3],
            depth: 0.1,
            ior: 1.5,
            thin: 0.0,
            rough: 0.0,
            dispersion: 0.0,
            haze: 0.0,
            haze_color: [1.0; 3],
            dirt: 0.0,
            scratches: 0.0,
            flaws: 0.0,
            flaw_size: 0.2,
            wavy: 0.0,
            wave_size: 0.3,
            bounces: 8,
        }
    }
}

/// Geister, Schutzschilde, Rauch, dünner Stoff, Hitzeflimmern
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct VeilDesc {
    /// Deckkraft beim Blick geradeaus, und was am Rand dazukommt
    pub opacity: f32,
    pub rim: f32,
    /// Wie schmal der Rand ist
    pub rim_power: f32,
    /// Nur Licht hinzufügen (`emissive`), nichts verdecken
    pub add: bool,
    /// So weit vor festen Dingen läuft der Schleier weich aus, in Metern
    pub soft: f32,
    /// Leuchten an der Linie, an der er feste Dinge berührt
    pub edge: f32,
    /// Verzerrt das Bild dahinter
    pub distort: f32,
    /// Fransen: 0 = gleichmäßig, 1 = zerrissen
    pub ragged: f32,
    /// Läuft zum Rand der Textur hin aus: Anteil des Halbmessers, 0 = bis zum Rand voll
    pub fade: f32,
    /// Größe des Musters in Metern und wie schnell es wandert, m/s
    pub scale: f32,
    pub flow: [f32; 3],
    /// Muster: "smoke", "cells" (Waben), "bands" (Streifen)
    pub pattern: String,
}
impl Default for VeilDesc {
    fn default() -> Self {
        Self {
            opacity: 0.5,
            rim: 0.0,
            rim_power: 3.0,
            add: false,
            soft: 0.1,
            edge: 0.0,
            distort: 0.0,
            ragged: 0.0,
            fade: 0.0,
            scale: 0.5,
            flow: [0.0, 0.2, 0.0],
            pattern: "smoke".into(),
        }
    }
}

/// Arten von Durchsichtigem, zugleich Maske für Strahlen. Gegenstück: shaders/glass_mat.slang
pub const SOLID: u32 = 1;
pub const PANE: u32 = 2;
pub const VEIL: u32 = 4;

/// `textured`: Die erste Lage des Materials liefert Farbe, Rauheit und Relief
pub(super) fn glass(name: &str, g: &GlassDesc, textured: bool) -> Result<GlassGpu> {
    ensure!(g.ior >= 1.0 && g.ior < 4.0, "Material '{name}': glass.ior must be between 1 and 4, it is {}", g.ior);
    ensure!(g.depth > 0.0, "Material '{name}': glass.depth must be greater than 0");
    let per_m = |c: f32| -c.clamp(1e-4, 1.0).ln() / if g.thin > 0.0 { g.thin } else { g.depth };
    Ok(GlassGpu {
        kind: if g.thin > 0.0 { PANE } else { SOLID },
        absorb: g.color.map(per_m),
        haze: per_m(1.0 - g.haze.clamp(0.0, 0.9999)),
        haze_color: g.haze_color,
        ior: g.ior,
        rough: g.rough,
        dispersion: g.dispersion,
        thick: g.thin,
        dirt: g.dirt,
        scratches: g.scratches,
        flaws: g.flaws,
        flaw_size: g.flaw_size.max(1e-3),
        wavy: g.wavy,
        scale: g.wave_size.max(1e-3),
        bounces: g.bounces.clamp(1, 16),
        textured: textured as u32,
        ..Zeroable::zeroed()
    })
}

pub(super) fn veil(name: &str, v: &VeilDesc, textured: bool) -> Result<GlassGpu> {
    let kinds = ["smoke", "cells", "bands"];
    let pattern = kinds.iter().position(|k| *k == v.pattern);
    let Some(pattern) = pattern else {
        anyhow::bail!("Material '{name}': unknown veil.pattern '{}'. Allowed: {}", v.pattern, kinds.join(", "))
    };
    Ok(GlassGpu {
        kind: VEIL,
        ior: 1.0,
        opacity: v.opacity,
        rim: v.rim,
        rim_power: v.rim_power,
        add: v.add as u32,
        soft: v.soft.max(1e-3),
        edge: v.edge,
        distort: v.distort,
        ragged: v.ragged,
        thick: v.fade.clamp(0.0, 1.0),
        scale: v.scale.max(1e-3),
        flow: v.flow,
        pattern: pattern as u32,
        bounces: 8,
        textured: textured as u32,
        ..Zeroable::zeroed()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colour_is_reached_at_depth() {
        let g = glass("x", &GlassDesc { color: [0.5, 1.0, 0.1], depth: 0.2, ..Default::default() }, false).unwrap();
        let after = g.absorb.map(|a| (-a * 0.2f32).exp());
        assert!((after[0] - 0.5).abs() < 1e-4 && (after[1] - 1.0).abs() < 1e-4 && (after[2] - 0.1).abs() < 1e-4);
        assert_eq!(g.kind, SOLID);
    }
    #[test]
    fn wrong_values_are_named() {
        let e = glass("x", &GlassDesc { ior: 0.5, ..Default::default() }, false).unwrap_err();
        assert!(e.to_string().contains("glass.ior"));
        let e = veil("x", &VeilDesc { pattern: "dots".into(), ..Default::default() }, false).unwrap_err();
        assert!(e.to_string().contains("smoke"));
    }
}
