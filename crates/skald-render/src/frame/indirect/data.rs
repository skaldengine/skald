//! Was die Shader über das Licht aus der Umgebung wissen. Gegenstück: shaders/indirect_types.slang
use bytemuck::{Pod, Zeroable};

/// Mehr Innenräume zählen nicht, die nächsten gewinnen
pub const ROOMS: usize = 32;
/// Zellen des Lichtspeichers und wie viele davon je Bild neu beleuchtet werden
pub const CELLS: u32 = 1 << 19;
pub const LIT: u32 = 16384;
/// Lichtfeld: Würfel, und wie viele Zellen jeder hat
pub const LEVELS: usize = 5;
pub const SIZE: [u32; 3] = [24, 16, 24];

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
    pub keys: u64,
    pub seen: u64,
    pub cells: u64,
    pub now: u64,
    pub last: u64,
    pub list: u64,
    pub vol: [[f32; 4]; LEVELS],
    pub vol_tex: [[u32; 2]; LEVELS],
    pub on: u32,
    pub fresh: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct VolumePush {
    pub f: u64,
    pub store: u64,
    pub level: u32,
    pub rays: u32,
    pub mid: [i32; 3],
    pub old: [i32; 3],
    pub out: [u32; 2],
    pub fresh: u32,
    pub pad: u32,
}
