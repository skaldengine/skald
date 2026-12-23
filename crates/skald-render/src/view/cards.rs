//! Bilder, die in einer 3D-Szene stehen.
use crate::Art;
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

/// Gegenstück: `Card` in shaders/cards.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct CardGpu {
    pub pos: [f32; 3],
    pub seed: f32,
    /// Halbe Breite und halbe Höhe als Richtungen in der Welt
    pub ax: [f32; 3],
    pub glow_power: f32,
    pub ay: [f32; 3],
    pub lit: f32,
    pub uv: [f32; 4],
    pub cell: [f32; 4],
    pub tint: [f32; 4],
    /// Stelle in [`Cards::art`]
    pub color: u32,
    pub normal: u32,
    pub glow: u32,
    /// [`crate::S_REPEAT`], [`S_CRISP`] und [`S_STILL`], ab Bit 8 die Lichtkanäle
    pub flags: u32,
    pub flash: u32,
    pub dissolve: f32,
    pub sway: f32,
    /// Von hier dorthin, wo es im letzten Bild stand
    pub back: [f32; 3],
}
/// Grob gemalt: Seine Punkte bleiben Quadrate
pub const S_CRISP: u32 = 16;
/// Sieht immer gleich aus: Das Glätten darf sich darauf verlassen, was im letzten Bild stand
pub const S_STILL: u32 = 32;

#[derive(Default)]
pub struct Cards {
    /// Erst was verdeckt, dann was nur leuchtet
    pub list: Vec<CardGpu>,
    /// So viele verdecken
    pub solid: u32,
    pub art: Vec<Arc<Art>>,
}
