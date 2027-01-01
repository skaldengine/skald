mod ahead;
mod back;
mod belts;
mod build;
mod cabin;
mod crash;
mod damp;
mod floor;
mod guide;
mod hands;
mod keep;
mod load;
mod marks;
mod meet;
mod noise;
mod note;
mod pace;
mod park;
mod parts;
mod rest;
mod roll;
mod ruts;
mod scars;
mod shove;
mod skids;
mod soil;
mod spawn;
mod spill;
mod spokes;
mod streets;
mod tape;
mod tick;
mod wipers;
mod wounds;

pub use back::put_back;
pub use guide::Guide;
pub(crate) use hands::Rim;
pub use keep::Kept;
pub use load::{LastTrack, Track};
pub use parts::Part;
pub use scars::Scars;
pub use skald_scene::cars::{Assist, Make, model_of};
pub(crate) use soil::snow;
pub use streets::Streets;
pub use wounds::Wounds;

use crate::world::World;
use glam::{Quat, Vec3};
use skald_drive::{
    Car, Surfaces,
    desc::Tune,
    pilot::Pilot,
    track::{Lap, Line, Pace, Place, Road},
};
use skald_land::Paving;
use std::{collections::BTreeMap, sync::Arc};

pub struct Garage {
    pub surfaces: Arc<Surfaces>,
    pub track: Option<Arc<Track>>,
    pub road: u32,
    pub cars: BTreeMap<u32, Vehicle>,
    parked: BTreeMap<u32, Vehicle>,
    pub help: f32,
    pub marks: marks::Marks,
    pub damp: Option<Box<damp::Drier>>,
    known: BTreeMap<u32, u8>,
    beds: soil::Beds,
    tape: Option<Box<tape::Tape>>,
    pub streets: Option<Box<Streets>>,
    seed: u64,
}
#[derive(Clone)]
pub struct Vehicle {
    pub make: Arc<Make>,
    pub stock: Arc<Make>,
    pub tunes: Vec<Tune>,
    pub car: Car,
    pub lap: Lap,
    pub place: Option<Place>,
    pub line: Option<Arc<Line>>,
    pub driver: Option<Driver>,
    pub guide: Option<Guide>,
    pub wheels: [u32; 4],
    pub calipers: [u32; 4],
    pub parts: Vec<Part>,
    pub cabin: cabin::Cabin,
    pub belts: belts::Belts,
    pub tyres: [String; 2],
    pub damage: f32,
    pub scars: Scars,
    pub wounds: Wounds,
    pub frail: f32,
    pub held: bool,
    pub led: bool,
    pub ahead: Option<Box<ahead::Ahead>>,
    pub draft: f32,
    pub ghost: f32,
    pub hands: hands::Hands,
    lies: bool,
    through: bool,
    sent: (Vec3, Quat, Vec3, Vec3),
    rest: rest::Rest,
    since_crash: f32,
    aground: f32,
    pub bang: f32,
    noise: noise::Noise,
    ruts: [glam::Vec2; 4],
}
#[derive(Clone)]
pub struct Driver {
    pub pilot: Pilot,
    pub pace: Arc<Pace>,
    basis: [f32; 4],
    back: (f32, u32),
}

impl Vehicle {
    pub fn wheel_turn(&self) -> f32 {
        cabin::turned(&self.make.desc, &self.car)
    }
    pub fn things(&self) -> impl Iterator<Item = u32> {
        let fixed = self.wheels.into_iter().chain(self.calipers).chain(self.cabin.things());
        let fixed = fixed.chain(self.belts.things());
        fixed.chain(self.parts.iter().map(|p| p.thing)).filter(|t| *t > 0)
    }
}
impl Garage {
    pub fn road(&self) -> Option<&Road> {
        self.track.as_ref().map(|t| &t.road)
    }
    pub fn own_road(&self) -> Option<&Road> {
        self.road().filter(|r| !r.desc.on_land())
    }
    pub fn paving(&self) -> Option<&Arc<Paving>> {
        self.track.as_ref().filter(|t| !t.road.desc.on_land()).map(|t| t.paving())
    }
}
impl World {
    pub fn car(&self, id: u32) -> Option<&Vehicle> {
        self.garage.as_ref()?.one(id)
    }
    pub fn car_mut(&mut self, id: u32) -> Option<&mut Vehicle> {
        self.garage.as_mut()?.one_mut(id)
    }
    pub fn on_road(&self, x: f32, z: f32) -> Option<f32> {
        self.garage.as_ref()?.own_road()?.height(x, z)
    }
    pub fn on_track(&self, along: f32, across: f32) -> Option<(Vec3, Quat, f32)> {
        let r = self.garage.as_ref()?.road()?;
        let s = r.wrap(along + r.start);
        let ((mut p, q), half) = (r.pose(s, across), r.at(s).half);
        if r.desc.on_land() {
            let g = self.phys.footing(self.height.as_deref(), 0).top(p.x, p.z, p.y + 0.1, 1.0);
            let bridge = across.abs() <= half && g.entity == 0 && g.y < p.y - 1.0;
            p.y = if bridge { p.y } else { g.y };
        }
        Some((p, q, half))
    }
    pub fn car_of(&self, id: u32) -> Option<u32> {
        let g = self.garage.as_ref()?;
        if g.one(id).is_some() {
            return Some(id);
        }
        g.cars.iter().chain(&g.parked).find(|(_, v)| v.things().any(|t| t == id)).map(|(k, _)| *k)
    }
}
