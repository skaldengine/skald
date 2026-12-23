//! Asset-Verarbeitung: Rohdaten aus Blender und den Textur-Generatoren werden für die GPU aufbereitet.
mod color;
pub mod gltf;
pub mod make;
pub mod mesh;
pub mod motion;
mod packed;
mod room;
pub mod speech;
pub mod texture;
pub use mesh::*;
pub use room::{Room, room};
pub use texture::*;
