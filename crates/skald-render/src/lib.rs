//! Skald-Renderer: GPU-gesteuerte Cluster-Geometrie, Raytracing-Licht, Entrauschen, Hochskalieren.
mod frame;
mod gpu_types;
mod renderer;
mod res;
mod view;
mod water;

pub use gpu_types::{LightGpu, MistGpu, Particle, RibbonVert, Stamp, Tread, UiItem, rows};
pub use renderer::{Quality, Renderer};
pub use res::*;
pub use skald_gpu::LOAD;
pub use view::*;
pub use water::{
    Cell, Cells, Edge, Hull, Live, SimDesc, SpringDesc, Swell, SwellDesc, TRAINS, Tide, Train, WaterDesc, WaterSet,
};
