pub mod art;
pub mod figure;
pub mod table;
pub mod tileset;

pub use art::{Art, Arts};

#[derive(Default)]
pub struct Flat {
    pub arts: Arts,
    pub sets: tileset::Sets,
    pub figs: figure::Figs,
}
