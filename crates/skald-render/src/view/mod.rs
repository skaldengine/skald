mod air;
mod camera;
mod cards;
mod contact;
mod crowded;
mod curve;
mod decal;
mod develop;
#[cfg(feature = "editor")]
mod edit;
mod effects;
mod env;
mod flat;
mod flat_air;
mod flat_spark;
mod flow;
mod frill;
mod instance;
mod plan;
mod room;
mod still;
mod volumes;

pub use air::*;
pub use camera::Camera;
pub use cards::*;
pub use contact::{ContactDesc, ContactGpu};
pub use crowded::nearest;
pub use curve::{CURVE, curve};
pub use decal::{Decal, FOREVER, MAX_DECALS, MAX_ON_THING, Wipe};
pub use develop::{Glare, Grade, Lens, Meter, Probe, Regions, Tone};
#[cfg(feature = "editor")]
pub use edit::*;
pub use effects::*;
pub use env::Env;
pub use flat::*;
pub use flat_air::*;
pub use flat_spark::*;
pub use flow::*;
pub use frill::Frill;
pub use instance::*;
pub use plan::*;
pub use room::Room;
pub use still::Still;
pub use volumes::*;

use crate::{
    Crowd, Field, Growth, Lamp, Marks, MistGpu, RibbonVert, Rubber, Sheet, Stamp, Tide, Tread, UiFrame, UiItem,
    WaterSet,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, RwLock},
};

#[derive(Default)]
pub struct View {
    pub cam: Camera,
    pub env: Env,
    pub air: AirView,
    pub time: f32,
    pub dt: f32,
    pub instances: Vec<Instance>,
    pub still: Still,
    pub left_out: u32,
    pub fields: Vec<Arc<Field>>,
    pub shades: Arc<BTreeMap<String, crate::Shade>>,
    pub waters: Arc<BTreeMap<String, crate::Shade>>,
    pub growth: Option<Growth>,
    pub crowd: Option<Crowd>,
    pub snow_cover: f32,
    pub snow_least: f32,
    pub fewer: f32,
    pub lights: Vec<Lamp>,
    pub effects: EffectsView,
    pub volumes: Vec<VolumeView>,
    pub ribbons: Vec<RibbonVert>,
    pub bands: Vec<crate::OwnLook>,
    pub compute: Arc<Vec<crate::ComputeDesc>>,
    pub asked: Vec<[u32; 2]>,
    pub screens: Vec<crate::ScreenView>,
    pub stamps: Vec<Stamp>,
    pub marks: Option<Arc<Mutex<Marks>>>,
    pub ui: Vec<UiItem>,
    pub ui_looks: Vec<crate::OwnLook>,
    pub frames: Vec<UiFrame>,
    pub sheets: Vec<Arc<Sheet>>,
    pub fires: Vec<FireView>,
    pub mists: Vec<MistGpu>,
    pub rooms: Vec<Room>,
    pub treads: Vec<Tread>,
    pub decals: Arc<Vec<Decal>>,
    pub water: Arc<WaterSet>,
    pub tide: Option<Tide>,
    pub drops: Vec<[f32; 4]>,
    pub plan: Option<Plan>,
    pub fade: f32,
    pub cut: bool,
    pub debug: u32,
    #[cfg(feature = "editor")]
    pub edit: Option<EditView>,
    pub probe: Option<Probe>,
    pub backdrop: f32,
    pub rubber: Option<Arc<RwLock<Rubber>>>,
    pub drying: Option<Arc<crate::Drying>>,
    pub land: Option<Arc<crate::LandLook>>,
    pub trail_heal: f32,
    pub cards: Option<Box<Cards>>,
    pub flat: Option<Box<FlatView>>,
    pub part: Option<Part>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Part {
    pub at: [u32; 2],
    pub size: [u32; 2],
    pub whole: [u32; 2],
    pub more: bool,
    pub flip: bool,
}
