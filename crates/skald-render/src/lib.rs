//! Skald-Renderer: GPU-gesteuerte Cluster-Geometrie, Raytracing-Licht, Entrauschen, Hochskalieren.
mod frame;
mod gpu_types;
mod res;
mod water;

pub use frame::*;
pub use gpu_types::{LightGpu, MistGpu, Particle, RibbonVert, Stamp, Tread, UiItem};
pub use res::*;
pub use water::{WaterDesc, WaterSet};
pub use skald_gpu::LOAD;
