//! Wasser und Luft einer 2D-Szene. Orte zählen wie bei den Bildern ab der Bildmitte.
use bytemuck::{Pod, Zeroable};

/// Gegenstück: `Pool` in shaders/flat_pool.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct PoolGpu {
    /// Links, unten, rechts, oben
    pub area: [f32; 4],
    pub color: [f32; 3],
    pub clear: f32,
    pub deep: [f32; 3],
    pub waves: f32,
    pub foam: [f32; 3],
    pub reflect: f32,
    /// Trägt der Renderer ein
    pub heights: [u32; 2],
    pub count: u32,
    pub behind: u32,
    pub glow: f32,
    pub flow: f32,
    /// Bildmitte in der Welt
    pub at: [f32; 2],
}
#[derive(Clone, Debug)]
pub struct PoolView {
    pub gpu: PoolGpu,
    pub heights: Vec<f32>,
}

/// Gegenstück: `Air` in shaders/flat_air.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WindGpu {
    pub color: [f32; 3],
    pub amount: f32,
    pub at: [f32; 2],
    pub wind: [f32; 2],
    /// Nur zwischen diesen Höhen in der Welt, gleich = überall
    pub between: [f32; 2],
    pub size: f32,
    pub lit: f32,
    /// 0 Nebel, 1 Regen, 2 Schnee, 3 Staub, 4 Sporen, 5 Laub
    pub kind: u32,
    /// Lagen hintereinander
    pub sheets: u32,
}
