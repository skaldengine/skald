mod bins;
mod glow;
mod gpu;
mod lamp;
mod slots;
mod store;

pub use glow::Glow;
pub(crate) use gpu::{LampsGpu, LightGpu};
pub use lamp::{KEYED, Lamp, Shape};
pub use store::Pictures;
pub(crate) use store::Store;

pub const MAX_LAMPS: usize = 16384;
pub(crate) const MAX_SHOWN: usize = 48;
pub(crate) const MAX_HIDDEN: usize = 48;
