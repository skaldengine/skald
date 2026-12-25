use crate::Origin;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ChainDesc {
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    pub name: String,
    pub model: String,
    pub from: Vec3,
    pub to: Vec3,
    pub a: String,
    pub b: String,
    pub loose: bool,
    pub link: f32,
    pub slack: f32,
    pub radius: f32,
    #[serde(rename = "box")]
    pub plank: Option<Vec3>,
    pub mass: f32,
    pub twist: f32,
    pub pair: f32,
    pub damping: f32,
    pub strength: f32,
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
