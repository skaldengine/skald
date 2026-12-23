//! `[[rope]]`: Seile, Ketten und Hängebrücken aus einzelnen Gliedern.
use crate::Origin;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ChainDesc {
    /// Woher es kommt, damit ein Klick ins Bild den Text findet
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    /// So heißen auch alle Glieder als Schlagwort
    pub name: String,
    /// Modell eines Gliedes, es liegt entlang x, die Mitte im Ursprung
    pub model: String,
    /// Anfang und Ende: Punkt in der Welt oder in den Achsen von `a` und `b`
    pub from: Vec3,
    pub to: Vec3,
    /// Dinge an den Enden, `name` oder `name/knochen`. Leer = an der Welt
    pub a: String,
    pub b: String,
    /// true: das Ende bei `to` hängt frei
    pub loose: bool,
    /// Abstand zweier Gelenke
    pub link: f32,
    /// Länge im Verhältnis zum Abstand der Enden, 1.05 hängt leicht durch
    pub slack: f32,
    pub radius: f32,
    /// Glied als Brett statt als Rundstab: halbe Kanten
    #[serde(rename = "box")]
    pub plank: Option<Vec3>,
    /// kg je Glied
    pub mass: f32,
    /// Jedes zweite Glied um so viele Grad verdreht, 90 bei Ketten
    pub twist: f32,
    /// Zwei Gelenke nebeneinander in diesem Abstand halten eine Brücke waagrecht
    pub pair: f32,
    /// Bremst das Schwingen der Glieder
    pub damping: f32,
    /// Reißt bei dieser Kraft in N, 0 = nie
    pub strength: f32,
    /// Klang und Staub beim Aufprall
    pub material: String,
    pub scale: f32,
}
impl Default for ChainDesc {
    fn default() -> Self {
        Self {
            origin: None,
            name: String::new(),
            model: String::new(),
            from: Vec3::ZERO,
            to: Vec3::ZERO,
            a: String::new(),
            b: String::new(),
            loose: false,
            link: 0.2,
            slack: 1.03,
            radius: 0.02,
            plank: None,
            mass: 0.4,
            twist: 0.0,
            pair: 0.0,
            damping: 0.6,
            strength: 0.0,
            material: String::new(),
            scale: 1.0,
        }
    }
}
impl ChainDesc {
    pub fn check(&self) -> Result<()> {
        let n = &self.name;
        ensure!(self.link > 0.02, "rope '{n}': link is the length of one link in metres, at least 0.02");
        ensure!(self.radius > 0.0 && self.mass > 0.0, "rope '{n}': radius and mass must be greater than zero");
        ensure!(self.slack >= 1.0, "rope '{n}': slack 1 is a tight rope, smaller values are not possible");
        Ok(())
    }
}
