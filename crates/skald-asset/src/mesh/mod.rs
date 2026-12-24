//! Netze: Rohdaten aus Blender (`.skraw`) werden zu Cluster-Hierarchien (`.skm`) verarbeitet.
//! Jeder Cluster kennt seinen eigenen Fehler und den seiner gröberen Eltern. Dadurch kann die GPU
//! pro Cluster entscheiden, welche Stufe sie zeichnet, ohne Risse und ohne Umschalt-Ruckler.
mod clean;
mod cook;
mod foliage;
mod hierarchy;
mod keep;
mod morph;
mod pack;
mod paged;
mod part_of;
mod parts;
mod raw;
mod ray;
mod rays;
mod reach;
mod seam;
mod shadow;
mod shrink;
#[cfg(test)]
mod tests;
mod thin;
mod types;
pub use morph::*;
pub use pack::*;
pub use paged::*;
pub(crate) use part_of::loose_parts;
pub use raw::RawMesh;
pub use rays::{RayLevel, RayPart, RayTri};
pub use reach::{Reach, Spot};
pub use types::*;

/// Ecken und Dreiecke je Cluster
const MAX_V: usize = 64;
const MAX_T: usize = 124;
/// Bei Formatänderung erhöhen, dann wird alles neu verarbeitet.
pub const MESH_VERSION: u32 = 33;
