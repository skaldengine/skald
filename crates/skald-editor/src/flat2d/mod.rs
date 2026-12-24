//! Was der Editor für 2D-Spiele zeigt: Bilder der Bögen und Sätze auf der Grafikkarte, und der Bereich für Kacheln.
//! Malen kann man sie im Bildbereich, siehe `viewport/craft/tiles/`.
pub mod art;
pub mod table;
pub mod tileset;

pub use art::{Art, Arts};

#[derive(Default)]
pub struct Flat {
    pub arts: Arts,
    /// Offener Satz Kacheln
    pub sets: tileset::Sets,
}
