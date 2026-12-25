mod act;
mod shape;
pub use act::{Chosen, Task};

use super::{HitDesc, Mount, Stance, Tie, Tied};
use crate::{
    anim::{ActDesc, Acts, Animator, BeastDesc, ClipSet, LifeDesc, RagdollDesc, SeatDesc},
    face::Face,
    scene::KeyLightDesc,
    traverse::{Marks, Travel},
};
use glam::Vec3;
use serde::Deserialize;
use skald_body::{cloth::ClothDesc, spring::SpringDesc};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct CharDesc {
    pub model: String,
    #[serde(default)]
    pub anims: String,
    pub moves: Option<String>,
    #[serde(default)]
    pub idle: String,
    pub face: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    pub hair: Vec<String>,
    pub beast: Option<BeastDesc>,
    pub seat: Option<SeatDesc>,
    #[serde(default = "one")]
    pub scale: f32,
    pub radius: f32,
    pub height: f32,
    #[serde(default = "eighty")]
    pub weight: f32,
    #[serde(default = "accel")]
    pub accel: f32,
    #[serde(default = "gap")]
    pub gap: f32,
    #[serde(default = "step")]
    pub step: f32,
    #[serde(default = "slope")]
    pub slope: f32,
    #[serde(default = "push")]
    pub push: f32,
    pub weapon: Option<WeaponDesc>,
    #[serde(default)]
    pub hurt: Vec<Spot>,
    #[serde(default = "one")]
    pub detail: f32,
    #[serde(default)]
    pub cloth: BTreeMap<String, ClothDesc>,
    #[serde(default)]
    pub spring: BTreeMap<String, SpringDesc>,
    #[serde(default = "one")]
    pub breath: f32,
    #[serde(default)]
    pub life: LifeDesc,
    #[serde(default)]
    pub hit: HitDesc,
    #[serde(default)]
    pub smash: crate::tick::SmashDesc,
    #[serde(default)]
    pub act: BTreeMap<String, ActDesc>,
    #[serde(default)]
    pub ragdoll: RagdollDesc,
    #[serde(default = "print")]
    pub print: [f32; 3],
    pub key_light: Option<KeyLightDesc>,
}
#[derive(Clone, Deserialize, Debug)]
pub struct Spot(pub String, pub String, pub f32, #[serde(default)] pub String);
fn second() -> f32 {
    0.115
}
fn one() -> f32 {
    1.0
}
fn eighty() -> f32 {
    80.0
}
fn accel() -> f32 {
    16.0
}
fn gap() -> f32 {
    0.15
}
fn step() -> f32 {
    0.35
}
fn push() -> f32 {
    450.0
}
fn slope() -> f32 {
    50.0
}
fn print() -> [f32; 3] {
    [0.15, 0.062, 0.05]
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct WeaponDesc {
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub offset: Vec3,
    #[serde(default)]
    pub rot: [f32; 3],
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default = "second")]
    pub second: f32,
    #[serde(default)]
    pub fist: Option<f32>,
    #[serde(default)]
    pub sheath: Option<String>,
    pub sling: Option<String>,
    pub blade: [f32; 3],
}

#[derive(Clone, Debug)]
pub enum Look {
    None,
    At(Vec3),
    Entity(u32),
}
#[derive(Clone, Debug)]
pub struct Attack {
    pub key: u32,
    pub from: Vec3,
    pub to: Vec3,
    pub radius: f32,
    pub bone: Option<usize>,
    pub last: Option<(Vec3, Vec3)>,
    pub done: Vec<u32>,
}
#[derive(Clone)]
pub struct Char {
    pub name: String,
    pub desc: Arc<CharDesc>,
    pub clips: Arc<ClipSet>,
    pub acts: Arc<Acts>,
    pub last_act: Option<Chosen>,
    pub anim: Animator,
    pub want: Vec3,
    pub vel: Vec3,
    pub vy: f32,
    pub gravity: f32,
    pub low: f32,
    pub accel: f32,
    pub yaw: f32,
    pub heading: Option<f32>,
    pub grounded: bool,
    pub stance: Stance,
    pub look: Look,
    pub ties: Vec<Tie>,
    pub reel: f32,
    pub pair: u32,
    pub root_scale: f32,
    pub attack: Option<Attack>,
    pub solid: bool,
    pub sinks: bool,
    pub hurtable: bool,
    pub frozen: bool,
    pub hurt: Vec<(usize, usize, f32)>,
    pub doll: Option<Box<super::Doll>>,
    pub slack: Vec<f32>,
    pub travel: Option<Box<Travel>>,
    pub marks: Marks,
    pub stow: f32,
    pub mount: Option<Mount>,
    pub face: Option<Box<Face>>,
    pub led: Option<crate::tick::Led>,
    pub slip: Vec3,
    pub key_light: f32,
}

impl Char {
    pub const GRAVITY: f32 = 19.0;
    pub(super) fn let_go(&mut self) {
        self.pair = 0;
        for t in std::mem::take(&mut self.ties) {
            match t.what {
                Tied::Hand(k) => self.anim.motion().reach(k, None, 0.2),
                Tied::Aim => self.anim.drop_aim(0.2),
            }
        }
    }
    pub(super) fn shift(&mut self, by: Vec3) {
        self.anim.shift(by);
        self.stance.shift(by);
        self.stance.on = 0;
        self.attack = None;
        self.let_go();
        self.doll = None;
        self.anim.worn = false;
        if let Some(t) = &mut self.travel {
            t.shift(by);
        }
        if let Some(p) = self.mount.as_mut().and_then(|m| m.place.as_mut()) {
            *p += by;
        }
        self.look = match self.look {
            Look::At(p) => Look::At(p + by),
            _ => Look::None,
        };
    }
}
