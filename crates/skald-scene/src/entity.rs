use super::{EffectRef, EmitterDesc, FireDesc, Hang, LightDesc, MistDesc, Origin};
use crate::{BoatDesc, LadderDesc, PlaneDesc, RopeDesc};
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_2d::{BodyDesc, SpriteDesc};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Scale {
    One(f32),
    Flat([f32; 2]),
    Each([f32; 3]),
}
impl Scale {
    pub fn vec(self) -> Vec3 {
        match self {
            Scale::One(s) => Vec3::splat(s),
            Scale::Flat([x, y]) => Vec3::new(x, y, 1.0),
            Scale::Each(s) => s.into(),
        }
    }
}

pub const MUD: [f32; 3] = [0.20, 0.135, 0.08];

#[derive(Clone, Default, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColliderDesc {
    pub shape: String,
    #[serde(default)]
    pub size: Vec<f32>,
    #[serde(default)]
    pub offset: Vec3,
    #[serde(default)]
    pub material: String,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub friction: Option<f32>,
    #[serde(default)]
    pub bounce: Option<f32>,
    #[serde(default)]
    pub fast: bool,
    #[serde(default)]
    pub carries: bool,
    #[serde(default)]
    pub gravity: Option<f32>,
    #[serde(default)]
    pub drag: Option<f32>,
    #[serde(default)]
    pub spin_drag: Option<f32>,
    #[serde(default)]
    pub lock: Vec<String>,
    #[serde(default)]
    pub center: Option<Vec3>,
    #[serde(default)]
    pub belt: Option<Vec3>,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EntityDesc {
    pub name: String,
    pub model: String,
    pub character: Option<String>,
    pub car: Option<String>,
    #[serde(deserialize_with = "skald_2d::de::point")]
    pub pos: Vec3,
    #[serde(deserialize_with = "skald_2d::de::turn")]
    pub rot: [f32; 3],
    pub scale: Scale,
    pub ground: bool,
    pub snow: f32,
    pub glow: f32,
    #[serde(deserialize_with = "skald_2d::de::color")]
    pub tint: [f32; 4],
    pub dirt: f32,
    pub dirt_color: [f32; 3],
    pub paint: BTreeMap<String, String>,
    pub shade: skald_render::Shade,
    pub visible: bool,
    pub wind: bool,
    pub rt: bool,
    pub rt_detail: f32,
    pub shelter: bool,
    pub far: f32,
    pub collider: Option<ColliderDesc>,
    pub mass: f32,
    pub falls: f32,
    pub breaks: bool,
    pub boat: Option<BoatDesc>,
    pub plane: Option<PlaneDesc>,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    pub channels: Vec<u8>,
    pub mark: u8,
    pub fire: Option<FireDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mist: Option<MistDesc>,
    pub effect: Option<EffectRef>,
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    #[serde(skip)]
    pub hang: Option<Box<Hang>>,
    #[serde(skip)]
    pub sound: Option<Box<EmitterDesc>>,
    pub climb: Option<bool>,
    pub ladder: Option<LadderDesc>,
    pub rope: Option<RopeDesc>,
    #[serde(deserialize_with = "skald_2d::named")]
    pub sprite: Option<SpriteDesc>,
    pub body: Option<BodyDesc>,
    pub parts: serde_json::Map<String, serde_json::Value>,
    #[serde(skip_serializing_if = "serde_json::Map::is_empty")]
    pub components: serde_json::Map<String, serde_json::Value>,
    pub save: bool,
}
impl Default for EntityDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            breaks: true,
            character: None,
            car: None,
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            scale: Scale::One(1.0),
            ground: false,
            snow: -1.0,
            glow: 0.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            dirt: 0.0,
            dirt_color: MUD,
            paint: BTreeMap::new(),
            shade: BTreeMap::new(),
            visible: true,
            wind: false,
            rt: true,
            rt_detail: 1.0,
            shelter: true,
            far: 0.0,
            collider: None,
            mass: 0.0,
            falls: 0.0,
            boat: None,
            plane: None,
            tags: vec![],
            light: None,
            channels: vec![1],
            mark: 0,
            fire: None,
            mist: None,
            effect: None,
            origin: None,
            hang: None,
            sound: None,
            climb: None,
            ladder: None,
            rope: None,
            sprite: None,
            body: None,
            parts: Default::default(),
            components: Default::default(),
            save: false,
        }
    }
}
impl EntityDesc {
    pub fn quat(&self) -> Quat {
        quat_deg(self.rot)
    }
    pub fn has_own_name(&self) -> bool {
        let part = self.origin.as_ref().is_some_and(|o| o.within.is_some());
        !self.name.is_empty() && (!part || self.name.contains('/'))
    }
}
pub fn quat_deg(r: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::YXZ, r[0].to_radians(), r[1].to_radians(), r[2].to_radians())
}
