//! Asset-Verarbeitung: Rohdaten aus Blender und den Textur-Generatoren werden für die GPU aufbereitet.
mod color;
pub mod gltf;
pub mod make;
pub mod mesh;
pub mod motion;
mod packed;
mod room;
pub mod shatter;
pub mod speech;
pub mod texture;
pub mod weave;
pub use mesh::*;
pub use room::{Room, apart, room};
pub use texture::*;
