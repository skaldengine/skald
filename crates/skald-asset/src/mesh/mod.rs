//! Netze: Rohdaten aus Blender (`.skraw`) werden zu Cluster-Hierarchien (`.skm`) verarbeitet.
//! Jeder Cluster kennt seinen eigenen Fehler und den seiner gröberen Eltern. Dadurch kann die GPU
//! pro Cluster entscheiden, welche Stufe sie zeichnet, ohne Risse und ohne Umschalt-Ruckler.
mod clean;
mod cook;
mod file;
mod foliage;
mod hierarchy;
mod morph;
mod pack;
mod part_of;
mod parts;
mod raw;
mod ray;
mod shrink;
#[cfg(test)]
mod tests;
mod thin;
mod types;
pub use morph::*;
pub use pack::*;
pub(crate) use part_of::loose_parts;
pub use raw::RawMesh;
pub use types::*;

/// Ecken und Dreiecke je Cluster
const MAX_V: usize = 64;
const MAX_T: usize = 124;
/// Bei Formatänderung erhöhen, dann wird alles neu verarbeitet.
pub const MESH_VERSION: u32 = 31;
