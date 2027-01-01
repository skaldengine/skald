mod accept;
mod boat;
mod camera;
pub mod cars;
mod climb;
mod curve;
mod cutscene;
mod decal;
mod effect;
mod entity;
mod file;
mod flat;
mod hang;
mod height;
mod indoor;
mod key_light;
mod lamp;
mod light;
mod load;
mod mist;
mod mood;
mod nav;
pub mod object;
mod origin;
mod physics;
mod place;
mod plane;
mod prefab;
mod prefab_spot;
mod random;
mod scatter;
mod sound;
mod spot;
mod surface;
pub mod weather;
mod zone;

pub use accept::AcceptDesc;
pub use boat::BoatDesc;
pub use camera::CamDesc;
pub use climb::{LadderDesc, RopeDesc};
pub use curve::{Curve, Named};
pub use cutscene::{CutAnim, CutDesc, CutFace, CutLine, CutSound, Ease, FlyKey, Focus, Point, ShotDesc, TrackDesc};
pub use decal::DecalDesc;
pub use effect::{EffectAt, EffectRef};
pub use entity::{ColliderDesc, EntityDesc, MUD, Scale, quat_deg};
pub use flat::FlatDesc;
pub use hang::Hang;
pub use height::{Height, Soil, Under};
pub use indoor::IndoorDesc;
pub use key_light::{KeyLight, KeyLightDesc};
pub use lamp::{Kind, LightDesc, Unit, bits, channels};
pub use light::FireDesc;
pub use load::HEAD;
pub use mist::{MistDesc, MistShape};
pub use mood::MoodDesc;
pub use nav::{AgentDesc, AirSpace, DoorDesc, HopDesc, NavDesc, PatchDesc};
pub use origin::{Origin, ThingKind};
pub use physics::{ChainDesc, ClothDesc, JointDesc, PhysicsDesc, PinDesc, VehicleDesc, VolumeDesc, WheelDesc};
pub use place::{COLUMNS, Column, FLAT as FLAT_COLUMNS, PlaceDesc, Row};
pub use plane::PlaneDesc;
pub use prefab::PrefabDesc;
pub use random::Rng;
pub use scatter::{Placed, ScatterDesc};
pub use skald_2d as flat2d;
pub use sound::{AmbienceDesc, DetailDesc, EmitterDesc, PortalDesc, SceneSound, When};
pub use spot::SpotDesc;
pub use surface::Surface;
pub use zone::{AUTO, ZoneDesc};

use crate::cars::{Assist, Make};
use crate::weather::{SkyDesc, WeatherDesc};
use glam::Vec2;
pub use skald_drive::street::TrafficDesc;
use skald_render::{ComputeDesc, Env, ScreenDesc, WaterDesc};
use skald_ui::settings::Presets;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug, Default)]
pub struct SceneDesc {
    pub env: Env,
    pub sky: Option<SkyDesc>,
    pub weather: Option<WeatherDesc>,
    pub camera: CamDesc,
    pub entity: Vec<EntityDesc>,
    pub place: Vec<PlaceDesc>,
    pub scatter: Vec<ScatterDesc>,
    pub light: Vec<LightDesc>,
    pub fire: Option<FireDesc>,
    pub key_light: KeyLightDesc,
    pub water: Vec<WaterDesc>,
    pub compute: Vec<ComputeDesc>,
    pub screen: Vec<ScreenDesc>,
    pub presets: Presets,
    pub mist: Vec<MistDesc>,
    pub decal: Vec<DecalDesc>,
    pub indoor: Vec<IndoorDesc>,
    pub mood: Vec<MoodDesc>,
    pub zone: Vec<ZoneDesc>,
    pub physics: PhysicsDesc,
    pub joint: Vec<JointDesc>,
    pub rope: Vec<ChainDesc>,
    pub cloth: Vec<ClothDesc>,
    pub vehicle: Vec<VehicleDesc>,
    pub volume: Vec<VolumeDesc>,
    pub nav: Option<NavDesc>,
    pub sound: SceneSound,
    pub flat: Option<Box<FlatDesc>>,
    pub sim: Option<String>,
    pub script: Option<String>,
    pub height: Option<String>,
    pub land: Option<String>,
    pub under: Under,
    pub grown: Vec<String>,
    pub firm: Vec<String>,
    pub preload: Vec<String>,
    pub brought: Vec<String>,
    pub remember: Option<bool>,
    pub signals: Vec<String>,
    pub accept: Vec<AcceptDesc>,
    pub track: Option<String>,
    pub road: String,
    pub assist: Option<Assist>,
    pub traffic: Option<TrafficDesc>,
    pub fleet: BTreeMap<String, Arc<Make>>,
    pub prefabs: BTreeMap<String, Arc<SceneDesc>>,
    lift: Vec<Lift>,
    pub warnings: Vec<String>,
    pub text: Arc<str>,
}
#[derive(Clone, Debug)]
struct Lift {
    at: Vec2,
    of: [Vec<usize>; 11],
}

impl SceneDesc {
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let own = self.entity.iter().map(|e| &e.model).chain(self.place.iter().flat_map(|p| &p.models));
        let all = own
            .chain(self.scatter.iter().flat_map(|s| &s.models))
            .chain(self.zone.iter().filter(|z| !z.is_auto()).map(|z| &z.stand_in));
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.models()).collect();
        let yard = self.rope.iter().map(|r| &r.model).chain(self.cloth.iter().map(|c| &c.model));
        let wheels = self.vehicle.iter().flat_map(|v| &v.wheel).map(|w| &w.model);
        let cars = self.fleet.values().flat_map(|c| c.models());
        let all = all.chain(&self.grown).chain(yard).chain(wheels).chain(kept);
        let street = self.traffic.iter().flat_map(|t| t.models());
        all.chain(cars).chain(street).chain([&self.road]).filter(|m| !m.is_empty())
    }
    pub fn descs(&self) -> impl Iterator<Item = &EntityDesc> {
        let kept: Vec<&EntityDesc> = self.prefabs.values().flat_map(|p| p.descs()).collect();
        self.entity.iter().chain(self.place.iter().map(|p| &p.base)).chain(kept)
    }
    pub fn paints(&self) -> impl Iterator<Item = &String> {
        let kept: Vec<&ClothDesc> = self.prefabs.values().flat_map(|p| &p.cloth).collect();
        let cloth = self.cloth.iter().chain(kept).flat_map(|c| c.paint.values());
        let own = self.descs().flat_map(|e| e.paint.values());
        own.chain(cloth).chain(self.decal.iter().map(|d| &d.material))
    }
    pub fn walls(&self) -> impl Iterator<Item = &String> {
        self.solids("mesh")
    }
    pub fn solids(&self, shape: &'static str) -> impl Iterator<Item = &String> {
        let mesh = move |e: &EntityDesc| e.collider.as_ref().is_some_and(|c| c.shape == shape);
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.solids(shape)).collect();
        let rows = self.place.iter().filter(move |p| mesh(&p.base)).flat_map(|p| &p.models);
        self.entity.iter().filter(move |e| mesh(e)).map(|e| &e.model).chain(rows).chain(kept).chain(&self.firm)
    }
}
