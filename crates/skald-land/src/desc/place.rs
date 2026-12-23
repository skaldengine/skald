//! `where`: wo eine Schicht, ein Boden, eine Pflanze oder eine Gegend gilt. Alle Bedingungen zusammen, jede mit weichem
//! Rand.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Where {
    pub at: Option<[f32; 2]>,
    pub radius: f32,
    /// Vieleck
    pub area: Vec<[f32; 2]>,
    /// Breite des Randes von Kreis und Vieleck
    pub soft: f32,
    pub height: Option<[f32; 2]>,
    /// Grad
    pub slope: Option<[f32; 2]>,
    /// Himmelsrichtung und Breite, in Grad
    pub faces: Option<[f32; 2]>,
    pub moist: Option<[f32; 2]>,
    pub light: Option<[f32; 2]>,
    pub curve: Option<[f32; 2]>,
    /// Wie dicht hohe Pflanzen stehen
    pub cover: Option<[f32; 2]>,
    /// Art oder Name einer Linie, eines Sees oder "water" → Meter
    pub near: BTreeMap<String, f32>,
    pub away: BTreeMap<String, f32>,
    /// Größe der Flecken und ihr Anteil
    pub noise: Option<[f32; 2]>,
    /// Anteil der Spanne, in dem die Werte ausblenden
    pub fade: f32,
    /// Wie ausgefranst der Rand von Böden und Pflanzen ist, 0 = glatt
    pub ragged: f32,
}
impl Default for Where {
    fn default() -> Self {
        Self {
            at: None,
            radius: 0.0,
            area: vec![],
            soft: 20.0,
            height: None,
            slope: None,
            faces: None,
            moist: None,
            light: None,
            curve: None,
            cover: None,
            near: BTreeMap::new(),
            away: BTreeMap::new(),
            noise: None,
            fade: 0.15,
            ragged: 0.6,
        }
    }
}
impl Where {
    /// Gilt überall?
    pub fn everywhere(&self) -> bool {
        *self == Self { soft: self.soft, fade: self.fade, radius: self.radius, ragged: self.ragged, ..Self::default() }
    }
}
