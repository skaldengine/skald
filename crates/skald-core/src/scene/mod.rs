//! Szenen als Text. Alles, was in der Welt steht, lässt sich in einer `.toml` lesen und ändern.
//! Jede Datei hier beschreibt die Schlüssel eines Themas, `[env]` und `[[water]]` stehen in `skald-render`.
mod camera;
mod curve;
mod cutscene;
mod entity;
mod lamp;
mod light;
mod mist;
mod random;
mod scatter;
mod surface;
mod zone;

pub use camera::CamDesc;
pub use curve::{Curve, Named};
pub use cutscene::{CutAnim, CutDesc, CutLine, CutSound, FlyKey, Point, ShotDesc};
pub use entity::{ColliderDesc, EntityDesc, Scale, quat_deg};
pub use lamp::{Kind, LightDesc, Unit, bits, channels};
pub use light::FireDesc;
pub use mist::{MistDesc, MistShape};
pub use random::Rng;
pub use scatter::{Placed, ScatterDesc};
pub use surface::Surface;
pub use zone::ZoneDesc;

use crate::assets::Assets;
use anyhow::{Result, ensure};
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
        let pics = if s.light.is_empty() { BTreeSet::new() } else { a.lamp_pictures() };
        for (i, l) in s.light.iter().enumerate() {
            l.check(&format!("scenes/{name}.toml: [[light]] no. {}", i + 1), false, &pics)?;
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
        Ok(s)
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        self.entity
            .iter()
            .map(|e| &e.model)
            .filter(|m| !m.is_empty())
            .chain(self.scatter.iter().flat_map(|s| &s.models))
            .chain(self.zone.iter().map(|z| &z.stand_in).filter(|m| !m.is_empty()))
    }
}
