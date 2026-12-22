//! Asset-Verarbeitung: Rohdaten aus Blender und den Textur-Generatoren werden für die GPU aufbereitet.
pub mod gltf;
pub mod make;
pub mod mesh;
pub mod texture;
pub use mesh::*;
pub use texture::*;
