//! `[[air]]`: Nebel, Regen, Schnee, Staub, Sporen und Laub über das ganze Bild. Gerechnet wird alles im Shader, deshalb
//! kostet auch dichter Regen fast nichts, und er hört nirgends auf.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AirKind {
    /// Schwaden
    #[default]
    Fog,
    Rain,
    Snow,
    /// Schwebende Punkte, die nur im Licht zu sehen sind
    Dust,
    /// Leuchtende Punkte
    Spores,
    Leaves,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AirDesc {
    pub kind: AirKind,
    pub layer: String,
    pub order: f32,
    pub color: [f32; 3],
    /// 0 bis 1
    pub amount: f32,
    /// Größe: Schwaden in Metern, Tropfen und Flocken als Faktor
    pub size: f32,
    /// Wind in m/s. Fallen tun Regen, Schnee und Laub von selbst
    pub wind: [f32; 2],
    /// Wie sehr Lampen darauf wirken
    pub lit: f32,
    /// Nur zwischen diesen Höhen: unten, oben. Nebel wird zu beiden hin dünner
    pub between: Option<[f32; 2]>,
    /// Nebel: so viele Lagen hintereinander. Die vorderen ziehen schneller am Bild vorbei
    pub sheets: u32,
}
impl Default for AirDesc {
    fn default() -> Self {
        Self {
            kind: AirKind::Fog,
            layer: String::new(),
            order: 60.0,
            color: [0.55, 0.65, 0.75],
            amount: 0.5,
            size: 1.0,
            wind: [0.3, 0.0],
            lit: 1.0,
            between: None,
            sheets: 1,
        }
    }
}
impl AirDesc {
    pub fn check(&self) -> Result<()> {
        ensure!((0.0..=1.0).contains(&self.amount), "air.amount goes from 0 to 1");
        ensure!(self.size > 0.0, "air.size has to be larger than 0");
        ensure!((1..=4).contains(&self.sheets), "air.sheets goes from 1 to 4");
        ensure!(self.sheets == 1 || self.kind == AirKind::Fog, "air.sheets is only for kind = \"fog\"");
        ensure!(self.between.is_none_or(|b| b[1] > b[0]), "air.between is [bottom, top], top has to be larger");
        Ok(())
    }
}
