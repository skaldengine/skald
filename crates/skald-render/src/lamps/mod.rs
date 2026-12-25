//! Lampen: was das Spiel beschreibt, ihr Platz auf der Karte und das Gitter, das zu jedem Ort die passenden kennt.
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

/// Mehr Lampen auf einmal rechnet der Renderer nicht. Die fernsten bleiben aus
pub const MAX_LAMPS: usize = 16384;
/// So viele sichtbare Lampenflächen zeichnet ein Bild, die größten zuerst
pub(crate) const MAX_SHOWN: usize = 48;
