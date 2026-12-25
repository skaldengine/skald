mod air;
mod build;
mod crowd;
mod far;
mod find;
mod key;
mod lay;
mod mesh;
mod spot;
mod stock;
mod store;
mod tile;

pub use air::{Air, AirDesc, Chunk};
pub use build::{Mark, Shape, Site, build, rim};
pub use crowd::{Grid, Jam, Mate, Ways, avoid};
pub use far::{Far, LEAST, Stretch};
pub use find::{Corner, Danger, Field, Filter, Leg, Path, Scratch, Via, Wall};
pub use key::Key;
pub use mesh::{Mesh, NONE, Ref, Spot, split};
pub use stock::Stock;
pub use store::{read_tiles, write_tiles};
pub use tile::{Jump, JumpKind, Poly, Tile};

use glam::Vec3;

pub const GROUND: u8 = 1;
pub const WATER: u8 = 2;
pub const DEEP: u8 = 3;
pub const OWN: u8 = 4;
pub const DOOR: u8 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub radius: f32,
    pub height: f32,
    pub step: f32,
    pub slope: f32,
    pub drop: f32,
    pub leap: f32,
    pub climb: f32,
    pub wade: f32,
}
impl Default for Body {
    fn default() -> Self {
        Self { radius: 0.35, height: 1.85, step: 0.35, slope: 46.0, drop: 0.0, leap: 0.0, climb: 0.0, wade: 0.9 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raster {
    pub cell: f32,
    pub cells: usize,
}
impl Default for Raster {
    fn default() -> Self {
        Self { cell: 0.16, cells: 100 }
    }
}
impl Raster {
    pub fn size(&self) -> f32 {
        self.cell * self.cells as f32
    }
    pub fn tile(&self, x: f32) -> i32 {
        (x / self.size()).floor() as i32
    }
}

pub(crate) fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}
pub(crate) fn side(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    (b.x - a.x) * (c.z - a.z) - (b.z - a.z) * (c.x - a.x)
}
pub(crate) fn onto(a: Vec3, b: Vec3, p: Vec3) -> (Vec3, f32) {
    let d = flat(b - a);
    let t = (flat(p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (a.lerp(b, t), t)
}
