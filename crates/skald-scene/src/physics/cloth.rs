//! `[[cloth]]`: Fahnen, Banner, Zelte, Tischtücher. Das Modell muss in `fabrics.toml` stehen.
use super::PinDesc;
use crate::Origin;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ClothDesc {
    /// Woher es kommt, damit ein Klick ins Bild den Text findet
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    pub name: String,
    pub model: String,
    pub pos: Vec3,
    /// Drehung um y, x, z in Grad
    pub rot: [f32; 3],
    pub scale: f32,
    /// Wo es festgemacht ist, leer = es fällt
    pub pin: Vec<PinDesc>,
    /// Anteil am Wind
    pub wind: f32,
    /// Reißt bei dieser Dehnung, sonst gilt `fabrics.toml`
    pub tear: Option<f32>,
    /// So viele Sekunden hängt es schon, wenn die Szene beginnt
    pub settle: f32,
    pub paint: BTreeMap<String, String>,
    pub tags: Vec<String>,
    /// Ab dieser Entfernung unsichtbar, 0 = nie
    pub far: f32,
}
impl Default for ClothDesc {
    fn default() -> Self {
        Self {
            origin: None,
            name: String::new(),
            model: String::new(),
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            scale: 1.0,
            pin: vec![],
            wind: 1.0,
            tear: None,
            settle: 1.5,
            paint: BTreeMap::new(),
            tags: vec![],
            far: 0.0,
        }
    }
}
impl ClothDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.model.is_empty(), "cloth '{}': model is missing", self.name);
        ensure!(self.scale > 0.0, "cloth '{}': scale must be above 0", self.name);
        self.pin.iter().try_for_each(PinDesc::check)
    }
}
