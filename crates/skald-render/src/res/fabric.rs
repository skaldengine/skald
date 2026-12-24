//! `fabric` eines Materials: woraus Stoff besteht und wie er fällt. Wie er leuchtet, steht in
//! `shaders/material_fabric.slang` und `shaders/composite_fabric.slang`.
use crate::gpu_types::PaintGpu;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Wie die Fäden liegen. Die Nummern kennt der Shader
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Weave {
    None,
    /// Leinwand: drüber, drunter
    Plain,
    /// Köper: schräge Grate wie bei Jeans
    Twill,
    /// Atlas: lange Fäden, glatt
    Satin,
    /// Maschen
    Knit,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FabricDesc {
    /// Multipliziert die Farbe der Lage `a`
    pub color: [f32; 3],
    /// Farbe des Flaums. Ohne Angabe die des Stoffs, etwas heller
    pub sheen: Option<[f32; 3]>,
    pub fuzz: f32,
    /// 0 = glatt wie Seide, 1 = matt wie Filz
    pub soft: f32,
    /// Lange Falten, die von oben nach unten laufen
    pub drape: f32,
    /// Ohne Angabe Leinwand, wenn das Material keine Texturen nennt, sonst keine
    pub weave: Option<Weave>,
    /// Dicke eines Fadens in Metern
    pub thread: f32,
    /// Farbiges Licht färbt ihn nicht, es macht ihn nur heller
    pub neutral: bool,
}
impl Default for FabricDesc {
    fn default() -> Self {
        Self {
            color: [1.0; 3],
            sheen: None,
            fuzz: 0.5,
            soft: 0.6,
            drape: 0.4,
            weave: None,
            thread: 0.0015,
            neutral: false,
        }
    }
}

/// `bare`: ohne Texturen. Stoff ist nie lackiert, deshalb steht er dort, wo sonst der Lack steht: `fabric_of` in
/// shaders/fabric_types.slang liest es so
pub(super) fn row(name: &str, c: &FabricDesc, bare: bool) -> Result<PaintGpu> {
    for (key, v) in [("fuzz", c.fuzz), ("soft", c.soft), ("drape", c.drape)] {
        ensure!((0.0..=1.0).contains(&v), "Material '{name}': fabric.{key} must be between 0 and 1, it is {v}");
    }
    ensure!(
        c.thread >= 1e-4 && c.thread < 0.1,
        "Material '{name}': fabric.thread is in metres and must be between 0.0001 and 0.1, it is {}",
        c.thread
    );
    ensure!(
        !(c.neutral && c.weave == Some(Weave::Satin)),
        "Material '{name}': fabric.neutral is for matt cloth, it does not go together with weave = \"satin\""
    );
    let weave = c.weave.unwrap_or(if bare { Weave::Plain } else { Weave::None });
    Ok(PaintGpu {
        flip: c.sheen.unwrap_or([-1.0; 3]),
        metal: c.fuzz,
        rough: c.soft,
        coat_rough: c.drape,
        flakes: c.thread,
        flake_size: weave as u32 as f32,
        peel: c.neutral as u32 as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threads_are_only_drawn_where_no_texture_has_them() {
        let c = FabricDesc::default();
        assert_eq!((row("x", &c, true).unwrap().flake_size, row("x", &c, false).unwrap().flake_size), (1.0, 0.0));
        let c = FabricDesc { weave: Some(Weave::Knit), ..c };
        assert_eq!(row("x", &c, false).unwrap().flake_size, 4.0);
    }
    #[test]
    fn wrong_values_are_named() {
        let e = row("coat", &FabricDesc { thread: 2.0, ..Default::default() }, true).unwrap_err().to_string();
        assert!(e.contains("coat") && e.contains("fabric.thread"));
        assert!(row("coat", &FabricDesc { fuzz: 1.5, ..Default::default() }, true).is_err());
    }
    #[test]
    fn neutral_cloth_is_marked_and_never_satin() {
        let c = FabricDesc { neutral: true, ..Default::default() };
        assert_eq!((row("x", &c, true).unwrap().peel, row("x", &Default::default(), true).unwrap().peel), (1.0, 0.0));
        let e = row("robe", &FabricDesc { weave: Some(Weave::Satin), ..c }, true).unwrap_err().to_string();
        assert!(e.contains("robe") && e.contains("fabric.neutral"));
    }
}
