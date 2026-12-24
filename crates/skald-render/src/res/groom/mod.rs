//! `groom` eines Materials: Haare und Fell, die auf seiner Fläche wachsen. Gezeichnet werden sie in `frame/hair`, wie
//! sie liegen, rechnet `shaders/hair_shape.slang` aus.
mod spots;

pub use spots::SpotDesc;
pub(in crate::res) use spots::spots;

use super::{GpuMesh, Resources};
use crate::{
    Instance,
    gpu_types::{GroomGpu, PaintGpu},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Farbkanal der Ecken, der die Länge regelt. Die Nummern kennt der Shader
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    #[default]
    None,
    Red,
    Green,
    Blue,
    Alpha,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct GroomDesc {
    /// Haare je Quadratzentimeter
    pub density: f32,
    /// Länge der längsten in Metern, und um welchen Anteil andere höchstens kürzer sind
    pub length: f32,
    pub vary: f32,
    /// Dicke an der Wurzel in Metern, und um welchen Anteil die Spitze dünner ist
    pub width: f32,
    pub taper: f32,
    /// Dorthin liegen sie, im Modell gemessen
    pub comb: [f32; 3],
    /// 0 = liegen an, 1 = stehen ab
    pub lift: f32,
    /// Wie weit sie sich auf ihrer Länge zu `comb` und dann zum Boden neigen
    pub bend: f32,
    pub fall: f32,
    /// Locken: Radius in Metern und Drehungen auf ganzer Länge
    pub curl: f32,
    pub turns: f32,
    /// Wie fest die Spitzen zu Strähnen zusammenlaufen, und deren Abstand in Metern
    pub clump: f32,
    pub clump_size: f32,
    /// Unordnung
    pub frizz: f32,
    /// Anteil der Unterwolle: halb so lang, dunkler, steht mehr ab
    pub under: f32,
    /// Faktoren für die Farbe des Materials an Wurzel und Spitze
    pub root: [f32; 3],
    pub tip: [f32; 3],
    /// Bewegung: Steifheit, Dämpfung, Gewicht und wie stark der Wind greift
    pub stiff: f32,
    pub damp: f32,
    pub weight: f32,
    pub wind: f32,
    pub mask: Channel,
    pub spots: Vec<SpotDesc>,
}
impl Default for GroomDesc {
    fn default() -> Self {
        Self {
            density: 40.0,
            length: 0.04,
            vary: 0.35,
            width: 0.00015,
            taper: 0.8,
            comb: [0.0, -0.3, 1.0],
            lift: 0.35,
            bend: 0.5,
            fall: 0.1,
            curl: 0.0,
            turns: 2.0,
            clump: 0.5,
            clump_size: 0.012,
            frizz: 0.2,
            under: 0.35,
            root: [0.55, 0.5, 0.45],
            tip: [1.15, 1.1, 1.05],
            stiff: 0.6,
            damp: 0.35,
            weight: 1.0,
            wind: 1.0,
            mask: Channel::None,
            spots: vec![],
        }
    }
}

impl GroomDesc {
    pub(super) fn check(&self, name: &str) -> Result<()> {
        for (key, v) in [
            ("vary", self.vary),
            ("taper", self.taper),
            ("lift", self.lift),
            ("bend", self.bend),
            ("fall", self.fall),
            ("clump", self.clump),
            ("frizz", self.frizz),
            ("under", self.under),
            ("stiff", self.stiff),
            ("damp", self.damp),
        ] {
            ensure!((0.0..=1.0).contains(&v), "Material '{name}': groom.{key} must be between 0 and 1, it is {v}");
        }
        for (key, v, [low, high]) in [
            ("length", self.length, [0.001, 2.0]),
            ("width", self.width, [2e-5, 0.01]),
            ("clump_size", self.clump_size, [0.001, 0.5]),
            ("curl", self.curl, [0.0, 0.2]),
        ] {
            ensure!(
                (low..=high).contains(&v),
                "Material '{name}': groom.{key} is in metres and must be between {low} and {high}, it is {v}"
            );
        }
        ensure!(
            self.density > 0.0 && self.density <= 1000.0,
            "Material '{name}': groom.density is in hairs per square centimetre and must be above 0 and at most 1000, \
             it is {}",
            self.density
        );
        for (key, v) in [("turns", self.turns), ("weight", self.weight), ("wind", self.wind)] {
            ensure!((0.0..=50.0).contains(&v), "Material '{name}': groom.{key} must be between 0 and 50, it is {v}");
        }
        ensure!(
            self.comb.iter().any(|c| c.abs() > 1e-4),
            "Material '{name}': groom.comb is a direction, it cannot be zero"
        );
        self.check_spots(name)?;
        Ok(())
    }
    /// Faktor für die Farbe von Fell im Mittel: Von der Wurzel ist wenig zu sehen
    pub(super) fn mean(&self) -> [f32; 3] {
        [0, 1, 2].map(|i| 0.3 * self.root[i] + 0.7 * self.tip[i])
    }
    /// Für die Shader der Haare. `more`: um so viel dicker, weil weniger wachsen als bestellt
    pub(crate) fn gpu(&self, more: f32) -> GroomGpu {
        let (spots, soft) = self.balls();
        GroomGpu {
            comb: self.comb,
            lift: self.lift,
            root: self.root,
            length: self.length,
            tip: self.tip,
            vary: self.vary,
            width: self.width * more,
            taper: self.taper,
            bend: self.bend,
            fall: self.fall,
            curl: self.curl,
            turns: self.turns,
            clump: self.clump,
            clump_size: self.clump_size,
            frizz: self.frizz,
            under: self.under,
            stiff: self.stiff,
            damp: self.damp,
            weight: self.weight,
            wind: self.wind,
            mask: self.mask as u32,
            spots,
            soft,
        }
    }
}
/// Was die Haut darunter wissen muss. Wo Haare wachsen, ist kein Lack: `groom_of` in shaders/material_groom.slang liest
/// es dort, wo er sonst steht
pub(super) fn row(name: &str, g: &GroomDesc) -> Result<PaintGpu> {
    g.check(name)?;
    let mean = g.mean();
    Ok(PaintGpu {
        flip: g.comb,
        metal: g.length,
        rough: mean[0],
        coat_rough: mean[1],
        flakes: mean[2],
        flake_size: g.mask as u32 as f32,
        peel: 0.0,
    })
}

/// Eine behaarte Fläche an einem Ding
pub(crate) struct Furry<'a> {
    /// Platz des Materials im Netz
    pub slot: u32,
    /// Seine Nummer in der Materialtabelle
    pub material: u32,
    pub groom: &'a GroomDesc,
}

impl Resources {
    /// Gibt es im Spiel überhaupt Haare aus einem Material?
    pub(crate) fn has_grooms(&self) -> bool {
        self.grooms > 0
    }
    /// Alles an diesem Ding, worauf Haare wachsen. Nur Figuren: Ihre Ecken liegen immer ganz auf der Karte
    pub(crate) fn furry<'a>(&'a self, i: &'a Instance) -> impl Iterator<Item = Furry<'a>> {
        let m: &GpuMesh = &self.meshes[i.mesh as usize];
        let on = self.grooms > 0 && i.skinned.is_some();
        let names = m.material_names.iter().enumerate().filter(move |_| on);
        names.filter_map(move |(slot, n)| {
            let n = i.paint.as_ref().and_then(|p| p.get(n)).filter(|n| self.material_ids.contains_key(*n)).unwrap_or(n);
            let material = *self.material_ids.get(n)?;
            let groom = self.descs[material as usize].1.groom.as_ref()?;
            Some(Furry { slot: slot as u32, material, groom })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_defaults_are_allowed_and_wrong_values_are_named() {
        assert!(GroomDesc::default().check("wolf").is_ok());
        let wrong = |g: GroomDesc| g.check("wolf").unwrap_err().to_string();
        let e = wrong(GroomDesc { length: 40.0, ..Default::default() });
        assert!(e.contains("wolf") && e.contains("groom.length") && e.contains("metres"), "{e}");
        assert!(wrong(GroomDesc { clump: 2.0, ..Default::default() }).contains("groom.clump"));
        assert!(wrong(GroomDesc { comb: [0.0; 3], ..Default::default() }).contains("direction"));
        assert!(wrong(GroomDesc { density: 0.0, ..Default::default() }).contains("density"));
        assert!(wrong(GroomDesc { density: f32::NAN, ..Default::default() }).contains("density"));
    }
    #[test]
    fn hair_that_stands_for_others_is_thicker() {
        let g = GroomDesc::default();
        assert_eq!(g.gpu(3.0).width, g.width * 3.0);
        assert_eq!(g.gpu(1.0).mask, 0);
        assert_eq!(GroomDesc { mask: Channel::Alpha, ..g }.gpu(1.0).mask, 4);
    }
    #[test]
    fn unknown_keys_are_errors() {
        assert!(serde_json::from_str::<GroomDesc>(r#"{"length": 0.1, "mask": "green"}"#).is_ok());
        assert!(serde_json::from_str::<GroomDesc>(r#"{"lenght": 0.1}"#).is_err());
    }
}
