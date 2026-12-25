//! Rohdaten aus Rust heraus schreiben: Modelle (`.skraw`), Höhenkarten (`.hgt`) und kachelnde Oberflächen aus Rauschen.
//! Damit entstehen das Startspiel (`skald new`), importierte Modelle und der Ersatz für fehlende Grundtexturen.
mod basic;
mod file;
mod moss;
mod noise;
mod raw;
mod surface;
pub use crate::color::{linear, srgb};
pub use basic::{BASIC, basic_set};
pub use file::{is_signed, save_height, save_png};
pub use noise::{Tile, fbm, fbm3, hash, rnd, st};
pub use surface::{Surface, Texel, mix};
