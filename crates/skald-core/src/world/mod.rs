mod body;
mod build;
mod calls;
mod character;
mod cost;
mod decals;
mod desc;
mod doll;
mod drape;
mod edit;
mod effects;
mod entity;
mod event;
pub(crate) mod films;
mod fires;
mod flesh;
mod furnish;
mod glide;
mod instances;
mod keep;
mod key_light;
mod kind;
mod lens;
mod lights;
mod lookout;
mod mire;
mod mirror;
mod mist;
mod mood;
mod mount;
mod objects;
mod others;
mod outlook;
mod pair;
mod panes;
mod place;
mod plot;
mod query;
mod scape;
mod scatter;
mod screens;
mod seam;
mod shade;
mod shade_water;
mod shoot;
mod sight;
mod slide;
mod slots;
mod spawn;
mod speech;
mod stance;
mod stand;
mod steps;
mod things;
mod tie;
mod tree;
mod view;
mod wet;
mod wiper;
mod wreck;
mod yard;
mod zone;

pub use calls::{Call, Calls};
pub use character::{Attack, Char, CharDesc, Chosen, Look, Task, WeaponDesc};
pub use cost::FigureCost;
pub use decals::Thrown;
pub use doll::{Doll, FallDesc, Fate, HitDesc, Reaction};
pub use drape::Cloths;
pub use edit::{Figure, Follow, Followed, Former, Puppet};
pub(crate) use edit::{SKY, WET};
pub use entity::{AttachTo, Body, Entity};
pub(crate) use entity::{ends_with, last};
pub use event::{AudioCmd, Event, Ring, Tune};
pub use films::{Film, Films, How};
pub use fires::{Blaze, Fires};
pub use glide::{Moment, Shown};
pub use keep::{Base, Kept};
pub use lens::Held;
pub use mood::{Moods, merge};
pub use mount::{Chair, Mount, Wheel};
pub use others::Others;
pub(crate) use outlook::{Stood, stood};
pub use pair::{PairHow, Pairs};
pub use panes::{Layout, MOST, Panes};
pub(crate) use scape::{Grove, PART, is_plant};
pub use scape::{Scape, region};
pub use screens::Screens;
pub use seam::{Goto, Moved, Seam};
pub use shade::Shades;
pub use shoot::{Shot, Struck};
pub use sight::Sight;
pub use stance::Stance;
pub use steps::Steps;
pub use things::{BOAT, CHAR, CLIMB, DRAWN, FLAT, HELD, LOOSE, NAMED, PLANE, SHINES, STUCK, Things};
pub use tie::{Tie, Tied};
pub(crate) use tree::Stage;
pub use tree::{Bond, Link, Tree};
pub use wreck::{Broken, Lie, Prop, Smash, Verdict, Wreck, Wrecks, judge};
pub(crate) use wreck::{hurt_of, levels};
pub use yard::{Blast, Cart, Impacts, Stir, Yard, end_in};
pub use zone::{Zone, ZoneCount};

use crate::{
    acoustics::Acoustics,
    assets::{Grasps, Height, Speech},
    audio::{Tape, book::Book},
    basin::Pools,
    effects::Library,
    flat::Shelf,
    fx::Fx,
    input::{Bits, Input},
    phys::Phys,
    scene::{Rng, SceneDesc},
    settings::Desk,
    ui::Ui,
    weather::Weather,
};
use glam::Vec3;
use kind::Kind;
use skald_render::{Camera, Field, Stamp, WaterSet};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, atomic::AtomicBool},
};

#[derive(Default)]
pub(crate) struct Asked {
    pub read: BTreeSet<String>,
    pub wrote: BTreeSet<String>,
    pub plants: bool,
    pub around: bool,
    pub sensed: AtomicBool,
    pub why: Option<String>,
}

pub struct World {
    pub entities: Things,
    pub tree: Tree,
    pub fields: Vec<Arc<Field>>,
    pub scene: SceneDesc,
    pub scene_name: String,
    pub(crate) asked: Asked,
    pub weather: Weather,
    pub time: f64,
    pub dt: f32,
    pub cam: Camera,
    pub panes: Panes,
    pub sight: Option<Sight>,
    pub moods: Moods,
    pub pairs: Pairs,
    pub cut: bool,
    pub shake: f32,
    pub fade: f32,
    pub rng: Rng,
    pub height: Option<Arc<Height>>,
    pub flat: Option<Box<crate::flat::Plane>>,
    pub phys: Phys,
    pub yard: Yard,
    pub wrecks: Wrecks,
    pub cloths: Cloths,
    pub fx: Fx,
    pub effects: Library,
    pub ui: Ui,
    pub audio: Vec<AudioCmd>,
    pub acoustics: Option<Box<Acoustics>>,
    pub book: Arc<Book>,
    pub tape: Option<Box<Tape>>,
    pub reel: Option<Box<crate::reel::Reel>>,
    pub stamps: Vec<Stamp>,
    mire: mire::Mire,
    pub decals: decals::Decals,
    pub water: Arc<WaterSet>,
    pub pools: Pools,
    pub zones: Vec<Zone>,
    pub scape: Option<Box<scape::Scape>>,
    pub grown: Vec<(u32, u32, Option<u64>)>,
    flood: Option<zone::Flood>,
    horizon: zone::Horizon,
    eye: Vec3,
    pub seen_from: Option<Vec3>,
    pub drops: Vec<[f32; 4]>,
    pub events: Vec<Event>,
    pub witness: Option<Vec<Event>>,
    pub input: Input,
    pub last_down: Bits,
    pub seat_last: [Bits; crate::input::SEATS.len()],
    pub desk: Desk,
    pub shelf: Arc<Shelf>,
    heard: Option<speech::Heard>,
    pub story: Arc<crate::story::Story>,
    pub texts: Arc<crate::texts::Texts>,
    pub memory: crate::save::Memory,
    pub saves: Arc<crate::save::Saves>,
    pub save_info: crate::save::SaveInfo,
    pub game_version: String,
    pub snap: Option<String>,
    pub charts: crate::chart::Charts,
    pub films: Films,
    pub muted: Bits,
    pub time_scale: f32,
    pub hitstop: f32,
    pub goto: Option<Goto>,
    pub prepare: Option<(String, Vec<String>)>,
    pub arrival: Option<serde_json::Value>,
    pub moved: Option<Moved>,
    pub lead: f64,
    pub quit: bool,
    pub store: serde_json::Map<String, serde_json::Value>,
    pub store_dirty: bool,
    pub log: Vec<String>,
    pub figures: FigureCost,
    pub crowd: Arc<crate::anim::motion::Crowd>,
    pub ai: crate::ai::Ai,
    pub sim: Option<Box<crate::sim::Living>>,
    pub speech: Speech,
    pub grasps: Grasps,
    pub garage: Option<Box<crate::cars::Garage>>,
    pub(crate) models: HashMap<String, Arc<skald_asset::MeshInfo>>,
    pub(crate) materials: BTreeSet<String>,
    pub shades: Shades,
    pub steps: Steps,
    pub screens: Screens,
    decal_materials: BTreeSet<String>,
    clear_materials: BTreeSet<String>,
    pub fires: Fires,
    pub pictures: BTreeSet<String>,
    chars: HashMap<String, Kind>,
    pub spare: skald_work::Spare<(Vec<skald_render::Instance>, skald_render::Still)>,
    slots: slots::Slots,
    next: u32,
    pub unwired: Vec<u32>,
    pub others: Others,
    pub base: Option<Box<Base>>,
    pub blind: bool,
    keys: key_light::Keys,
    pub seen: bool,
}

impl World {
    pub fn clock(&self) -> f32 {
        (self.time + self.lead) as f32
    }
    pub fn materials_of(&self, model: &str) -> &[String] {
        self.models.get(model).map_or(&[], |m| &m.materials)
    }
    pub fn edge(&self) -> u32 {
        self.next
    }
    pub fn new_id(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }
    pub(crate) fn set_next_id(&mut self, n: u32) {
        self.next = n;
    }
    #[inline]
    pub fn index(&self, id: u32) -> Option<usize> {
        self.entities.at(id)
    }
    #[inline]
    pub fn get(&self, id: u32) -> Option<&Entity> {
        self.index(id).map(|i| &self.entities[i])
    }
    #[inline]
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Entity> {
        self.index(id).map(|i| &mut self.entities[i])
    }
    pub fn find(&self, name: &str) -> Option<u32> {
        self.entities.named(name).map(|e| e.id)
    }
    pub fn shake(&mut self, a: f32) {
        self.shake = (self.shake + a).min(1.4);
    }
}
