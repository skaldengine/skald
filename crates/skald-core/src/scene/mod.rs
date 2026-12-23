//! Szenen als Text. Alles, was in der Welt steht, lässt sich in einer `.toml` lesen und ändern.
//! Jede Datei hier beschreibt die Schlüssel eines Themas, `[env]` und `[[water]]` stehen in `skald-render`.
mod camera;
mod cutscene;
mod entity;
mod light;
mod physics;
mod random;
mod scatter;
mod surface;
mod zone;

pub use camera::CamDesc;
pub use cutscene::{CutAnim, CutDesc, CutLine, CutSound, FlyKey, Point, ShotDesc};
pub use entity::{ColliderDesc, EntityDesc, Scale, quat_deg};
pub use light::{FireDesc, LightDesc, MistDesc};
pub use physics::{ClothDesc, JointDesc, PhysicsDesc, RopeDesc, VehicleDesc, VolumeDesc};
pub use random::Rng;
pub use scatter::{Placed, ScatterDesc};
pub use surface::Surface;
pub use zone::ZoneDesc;

use crate::assets::Assets;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use skald_render::{Env, WaterDesc};
use std::collections::BTreeSet;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SceneDesc {
    pub env: Env,
    pub camera: CamDesc,
    pub entity: Vec<EntityDesc>,
    pub scatter: Vec<ScatterDesc>,
    pub light: Vec<LightDesc>,
    pub fire: Option<FireDesc>,
    pub water: Vec<WaterDesc>,
    pub mist: Vec<MistDesc>,
    /// Teile einer großen Welt, die mit der Kamera kommen und gehen
    pub zone: Vec<ZoneDesc>,
    /// Regeln für lose Körper, Gelenke, Seile und Räume mit eigener Schwerkraft
    pub physics: PhysicsDesc,
    pub joint: Vec<JointDesc>,
    pub rope: Vec<RopeDesc>,
    pub cloth: Vec<ClothDesc>,
    pub vehicle: Vec<VehicleDesc>,
    pub volume: Vec<VolumeDesc>,
    /// Luau-Datei, die diese Szene steuert
    pub script: Option<String>,
    /// Eigene Höhenkarte statt der aus game.toml
    pub height: Option<String>,
    /// Modelle, Figuren und Materialien, die nur das Skript dieser Szene benutzt. Zählt bei `load = "scene"`
    pub preload: Vec<String>,
}

impl SceneDesc {
    pub fn load(a: &Assets, name: &str) -> Result<Self> {
        let s: Self = a.toml(&format!("scenes/{name}.toml"))?;
        let mut seen = BTreeSet::new();
        for (i, w) in s.water.iter().enumerate() {
            ensure!(
                w.path.len() >= 2 || (w.path.is_empty() && w.size[0] > 0.0 && w.size[1] > 0.0),
                "scenes/{name}.toml: [[water]] no. {} needs either a path with at least \
                 two points [x, y, z, width] or a size",
                i + 1
            );
        }
        for (i, e) in s.entity.iter().enumerate() {
            ensure!(
                !e.model.is_empty()
                    || e.character.is_some()
                    || e.collider.is_some()
                    || e.light.is_some()
                    || e.fire.is_some(),
                "scenes/{name}.toml: [[entity]] no. {} ('{}') needs model, character, light, fire or collider",
                i + 1,
                e.name
            );
            ensure!(
                e.name.is_empty() || seen.insert(&e.name),
                "scenes/{name}.toml: the name '{}' is used twice",
                e.name
            );
        }
        s.check_zones(a, name)?;
        s.check_physics().with_context(|| format!("scenes/{name}.toml"))?;
        Ok(s)
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        self.entity
            .iter()
            .map(|e| &e.model)
            .filter(|m| !m.is_empty())
            .chain(self.scatter.iter().flat_map(|s| &s.models))
            .chain(self.zone.iter().map(|z| &z.stand_in).filter(|m| !m.is_empty()))
            .chain(self.rope.iter().map(|r| &r.model).filter(|m| !m.is_empty()))
            .chain(self.cloth.iter().map(|c| &c.model))
            .chain(self.vehicle.iter().flat_map(|v| &v.wheel).map(|w| &w.model).filter(|m| !m.is_empty()))
    }
}
