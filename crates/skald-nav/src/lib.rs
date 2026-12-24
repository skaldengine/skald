//! Wege durch die Welt: Netze aus begehbaren Flächen, Suche darin, Ausweichen in Mengen, Flug durch freie Luft.
//! Weiß nichts von Dingen, Skripten und Physik. Gleiche Eingaben ergeben immer dasselbe.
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

/// Flächenarten mit fester Bedeutung. Eigene der Szene folgen ab `OWN`, Türen ab `DOOR`.
pub const GROUND: u8 = 1;
pub const WATER: u8 = 2;
pub const DEEP: u8 = 3;
pub const OWN: u8 = 4;
pub const DOOR: u8 = 64;

/// Wer auf dem Netz geht. Jede Größe hat ihr eigenes Netz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub radius: f32,
    pub height: f32,
    /// Höchste Stufe
    pub step: f32,
    /// Steilster Boden in Grad
    pub slope: f32,
    /// So tief springt sie hinunter, so weit über eine Lücke, so hoch klettert sie. 0 = nie
    pub drop: f32,
    pub leap: f32,
    pub climb: f32,
    /// So tiefes Wasser durchwatet sie; tieferes ist `DEEP`
    pub wade: f32,
}
impl Default for Body {
    fn default() -> Self {
        Self { radius: 0.35, height: 1.85, step: 0.35, slope: 46.0, drop: 0.0, leap: 0.0, climb: 0.0, wade: 0.9 }
    }
}
/// Raster aller Netze einer Szene
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raster {
    /// Kante einer Zelle in Metern
    pub cell: f32,
    /// Zellen je Kachel und Kante
    pub cells: usize,
}
impl Default for Raster {
    fn default() -> Self {
        Self { cell: 0.16, cells: 100 }
    }
}
impl Raster {
    /// Kante einer Kachel in Metern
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
/// Doppelte Fläche des Dreiecks in der Ebene. Positiv: `c` liegt links von a → b (x nach rechts, z nach oben)
pub(crate) fn side(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    (b.x - a.x) * (c.z - a.z) - (b.z - a.z) * (c.x - a.x)
}
/// Nächster Punkt auf der Strecke a b, gemessen in der Ebene, und sein Anteil
pub(crate) fn onto(a: Vec3, b: Vec3, p: Vec3) -> (Vec3, f32) {
    let d = flat(b - a);
    let t = (flat(p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (a.lerp(b, t), t)
}
