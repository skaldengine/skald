//! `[[zone]]`: ein Stück einer großen Welt. Es steht als eigene Szene in einer Datei und ist nur da, wenn die Kamera in
//! seine Nähe kommt.
use super::SceneDesc;
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use skald_ui::Folder;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneDesc {
    /// Datei in `scenes/`
    pub scene: String,
    /// Wohin ihr Nullpunkt kommt
    #[serde(default)]
    pub pos: Vec3,
    /// Kanten in x und z, um `pos` herum
    pub size: [f32; 2],
    /// So nah muss die Kamera dem Rand kommen, in Metern
    #[serde(default = "near")]
    pub near: f32,
    /// Grobes Modell, das aus der Ferne für sie dasteht. `auto`: Die Engine macht es aus der Zone
    #[serde(default)]
    pub stand_in: String,
}
fn near() -> f32 {
    150.0
}
/// Als `stand_in`: eine Fernsicht, die die Engine selbst macht
pub const AUTO: &str = "auto";

impl ZoneDesc {
    pub fn is_auto(&self) -> bool {
        self.stand_in == AUTO
    }
    /// Abstand zum Rand in der Ebene, 0 = darin
    pub fn distance(&self, p: Vec3) -> f32 {
        let d = (Vec2::new(p.x - self.pos.x, p.z - self.pos.z).abs() - Vec2::from(self.size) * 0.5).max(Vec2::ZERO);
        d.length()
    }
}

impl SceneDesc {
    /// Gehört diese Szene als Zone zu einer anderen?
    pub fn is_zone(a: &Folder, name: &str) -> bool {
        let of = |s: &String| Self::read(a, s).is_ok_and(|d| d.zone.iter().any(|z| z.scene == name));
        a.list("scenes", "toml").iter().any(of)
    }
    /// Passen die Zonen zusammen? Namen müssen in der ganzen Welt eindeutig sein.
    pub(super) fn check_zones(&self, a: &Folder, name: &str) -> Result<()> {
        let named = |d: &Self| d.entity.iter().filter(|e| e.has_own_name()).map(|e| e.name.clone()).collect::<Vec<_>>();
        let mut owner: BTreeMap<String, String> = if self.zone.is_empty() {
            Default::default()
        } else {
            named(self).into_iter().map(|n| (n, name.into())).collect()
        };
        for z in &self.zone {
            let here = || format!("scenes/{name}.toml, zone '{}'", z.scene);
            ensure!(
                z.size[0] > 0.0 && z.size[1] > 0.0 && z.near >= 0.0,
                "{}: size needs two positive lengths, near must not be negative",
                here()
            );
            ensure!(
                !(z.is_auto() && self.is_flat()),
                "{}: stand_in = \"auto\" works only in 3D, leave it out in a scene with [canvas]",
                here()
            );
            let d = Self::read(a, &z.scene).with_context(here)?;
            ensure!(d.zone.is_empty(), "{}: a zone cannot contain zones of its own", here());
            ensure!(d.land.is_none(), "{}: a zone cannot bring a land, that belongs into scenes/{name}.toml", here());
            for n in named(&d) {
                if let Some(o) = owner.insert(n.clone(), z.scene.clone()) {
                    anyhow::bail!("{}: the name '{n}' is already used in scenes/{o}.toml", here());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distance_starts_at_the_edge() {
        let z = ZoneDesc {
            scene: String::new(),
            pos: Vec3::new(100.0, 5.0, 0.0),
            size: [40.0, 20.0],
            near: 1.0,
            stand_in: String::new(),
        };
        assert_eq!(z.distance(Vec3::new(110.0, 90.0, -8.0)), 0.0);
        assert_eq!(z.distance(Vec3::new(123.0, 0.0, 14.0)), 5.0);
    }
}
