use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type When = BTreeMap<String, [f32; 2]>;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SceneSound {
    pub space: bool,
    pub reverb: f32,
    pub echo: f32,
    pub ground: String,
    pub walls: String,
    pub rays: usize,
    pub bodies: bool,
    pub emitter: Vec<EmitterDesc>,
    pub ambience: Vec<AmbienceDesc>,
    pub portal: Vec<PortalDesc>,
}
impl Default for SceneSound {
    fn default() -> Self {
        Self {
            space: false,
            reverb: 1.0,
            echo: 1.0,
            ground: "earth".into(),
            walls: "stone".into(),
            rays: 12,
            bodies: false,
            emitter: vec![],
            ambience: vec![],
            portal: vec![],
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub sound: String,
    pub pos: Vec3,
    pub on: String,
    pub path: Vec<Vec3>,
    #[serde(rename = "box")]
    pub cube: Vec3,
    pub yaw: f32,
    pub vol: f32,
    pub pitch: f32,
    pub range: Option<f32>,
    pub size: Option<f32>,
    pub values: Option<[f32; 4]>,
    pub every: Option<[f32; 2]>,
    pub when: When,
    pub fade: f32,
}
impl Default for EmitterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            sound: String::new(),
            pos: Vec3::ZERO,
            on: String::new(),
            path: vec![],
            cube: Vec3::ZERO,
            yaw: 0.0,
            vol: 1.0,
            pitch: 1.0,
            range: None,
            size: None,
            values: None,
            every: None,
            when: When::new(),
            fade: 1.0,
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AmbienceDesc {
    pub sound: String,
    pub vol: f32,
    pub values: Option<[f32; 4]>,
    pub pos: Vec3,
    pub size: Vec3,
    pub edge: f32,
    pub outside: bool,
    pub when: When,
    pub fade: f32,
    pub detail: Vec<DetailDesc>,
}
impl Default for AmbienceDesc {
    fn default() -> Self {
        Self {
            sound: String::new(),
            vol: 1.0,
            values: None,
            pos: Vec3::ZERO,
            size: Vec3::ZERO,
            edge: 5.0,
            outside: false,
            when: When::new(),
            fade: 2.0,
            detail: vec![],
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct DetailDesc {
    pub sound: String,
    pub every: [f32; 2],
    pub distance: [f32; 2],
    pub height: [f32; 2],
    pub vol: [f32; 2],
    pub pitch: [f32; 2],
    pub size: Option<f32>,
    pub range: Option<f32>,
    pub when: When,
}
impl Default for DetailDesc {
    fn default() -> Self {
        Self {
            sound: String::new(),
            every: [5.0, 15.0],
            distance: [8.0, 25.0],
            height: [0.0, 5.0],
            vol: [0.6, 1.0],
            pitch: [0.95, 1.05],
            size: None,
            range: None,
            when: When::new(),
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PortalDesc {
    pub name: String,
    pub pos: Vec3,
    pub size: [f32; 2],
    pub yaw: f32,
    pub open: f32,
    pub loss: [f32; 3],
}
impl Default for PortalDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            pos: Vec3::ZERO,
            size: [1.0, 2.0],
            yaw: 0.0,
            open: 1.0,
            loss: [-14.0, -24.0, -36.0],
        }
    }
}
impl SceneSound {
    pub(super) fn check(&self, at: &str) -> Result<()> {
        for (i, e) in self.emitter.iter().enumerate() {
            let n = i + 1;
            ensure!(!e.sound.is_empty(), "{at}: [[sound.emitter]] no. {n} needs a sound");
            ensure!(e.path.len() != 1, "{at}: [[sound.emitter]] no. {n}: a path needs at least two points");
            ensure!(e.path.is_empty() || e.on.is_empty(), "{at}: [[sound.emitter]] no. {n}: use either path or on");
        }
        for (i, a) in self.ambience.iter().enumerate() {
            let n = i + 1;
            ensure!(
                !a.sound.is_empty() || !a.detail.is_empty(),
                "{at}: [[sound.ambience]] no. {n} needs a sound or at least one [[sound.ambience.detail]]"
            );
            ensure!(
                a.detail.iter().all(|d| !d.sound.is_empty() && d.every[0] > 0.0),
                "{at}: [[sound.ambience]] no. {n}: every detail needs a sound, and `every` must be greater than 0"
            );
        }
        let named = |p: &PortalDesc| p.size[0] > 0.0 && p.size[1] > 0.0;
        ensure!(self.portal.iter().all(named), "{at}: the size of a [[sound.portal]] must be greater than 0");
        Ok(())
    }
    pub fn shift(&mut self, by: Vec3) {
        for e in self.emitter.iter_mut().filter(|e| e.on.is_empty()) {
            e.pos += by;
            e.path.iter_mut().for_each(|p| *p += by);
        }
        self.ambience.iter_mut().for_each(|a| a.pos += by);
        self.portal.iter_mut().for_each(|p| p.pos += by);
    }
    pub fn named(&self) -> impl Iterator<Item = &str> {
        let e = self.emitter.iter().map(|e| e.sound.as_str());
        let a = self.ambience.iter().flat_map(|a| {
            std::iter::once(a.sound.as_str()).chain(a.detail.iter().map(|d| d.sound.as_str())).filter(|s| !s.is_empty())
        });
        e.chain(a)
    }
}
