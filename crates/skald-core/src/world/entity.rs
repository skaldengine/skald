use super::{Char, tree::Bond};
use crate::{
    phys::{BoatDesc, Flight},
    scene::{ColliderDesc, EffectAt, EmitterDesc, FireDesc, LightDesc, MistDesc, Origin},
    traverse::{Cord, LadderDesc},
};
use glam::{Mat4, Quat, Vec3};
use skald_render::{Decal, Shade};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone)]
pub struct Entity {
    pub id: u32,
    pub name: String,
    pub model: String,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    pub prev: Mat4,
    pub shown: bool,
    pub snow: f32,
    pub wet: f32,
    pub glow: f32,
    pub tint: [f32; 4],
    pub dirt: f32,
    pub dirt_color: [f32; 3],
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    pub shade: Option<Arc<Shade>>,
    pub variation: f32,
    pub dissolve: f32,
    pub visible: bool,
    pub switched_off: bool,
    pub wind: bool,
    pub rt: bool,
    pub rt_detail: f32,
    pub shelter: bool,
    pub unseen: bool,
    pub held: Option<super::Held>,
    pub far: f32,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    pub channels: u8,
    pub mark: u8,
    pub scars: u32,
    pub fire: Option<FireDesc>,
    pub mist: Option<MistDesc>,
    pub effect: Option<EffectAt>,
    pub sprite: Option<Box<crate::flat::Sprite>>,
    pub body2: Option<Box<crate::flat::Body2>>,
    pub char: Option<Box<Char>>,
    pub bond: Bond,
    pub roams: bool,
    pub body: Option<Body>,
    pub decals: Arc<Vec<Decal>>,
    pub breaks: bool,
    pub falls: f32,
    pub boat: Option<Arc<BoatDesc>>,
    pub plane: Option<Box<Flight>>,
    pub origin: Option<Arc<Origin>>,
    pub row: Option<u32>,
    pub climb: Option<bool>,
    pub ladder: Option<LadderDesc>,
    pub sound: Option<Box<EmitterDesc>>,
    pub rope: Option<Box<Cord>>,
    pub soak: [f32; 2],
    pub parts: Option<Arc<serde_json::Map<String, serde_json::Value>>>,
    pub components: Option<Arc<serde_json::Map<String, serde_json::Value>>>,
    pub saved: Option<Arc<(crate::scene::EntityDesc, crate::save::Thing)>>,
}
#[derive(Clone)]
pub struct Body {
    pub desc: Arc<ColliderDesc>,
    pub mass: f32,
    pub on: bool,
    pub at: (Vec3, Quat, Vec3),
    pub rode: (Vec3, Quat),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttachTo {
    Root,
    Fixed,
    Hand(usize),
    Bone(usize),
}
pub(crate) fn last(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or_default()
}
pub(crate) fn ends_with(path: &str, word: &str) -> bool {
    path.strip_suffix(word).is_some_and(|front| front.is_empty() || front.ends_with('/'))
}
impl Entity {
    pub(crate) fn is_called(&self, word: &str) -> bool {
        ends_with(&self.name, word)
    }
    pub(crate) fn switch(&mut self, on: bool) {
        (self.visible, self.switched_off) = (on, !on);
    }
    pub(crate) fn appears(&self, with: bool) -> bool {
        with && !self.switched_off
    }
    #[inline]
    pub fn xform(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rot, self.pos)
    }
}
