//! Asset-Verarbeitung: Rohdaten aus Blender und den Textur-Generatoren werden für die GPU aufbereitet.
mod color;
pub mod gltf;
pub mod make;
pub mod mesh;
mod packed;
pub mod shatter;
pub mod texture;
pub mod weave;
pub use mesh::*;
pub use texture::*;
