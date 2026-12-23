//! Was die Shader über das Licht aus der Umgebung wissen. Gegenstück: shaders/indirect_types.slang
use bytemuck::{Pod, Zeroable};

/// Mehr Innenräume zählen nicht, die nächsten gewinnen
pub const ROOMS: usize = 32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct RoomGpu {
    pub pos: [f32; 3],
    pub amount: f32,
    pub half: [f32; 3],
    pub fade: f32,
    pub turn: [f32; 2],
    pub pad: [f32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct IndirectGpu {
    pub rooms: u64,
    pub rooms_n: u32,
    pub indoor: f32,
}
