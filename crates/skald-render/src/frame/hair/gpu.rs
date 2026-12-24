//! Was die Shader der Haare lesen. Gegenstück: shaders/hair_types.slang
use crate::{frame::Ctx, gpu_types::GroomGpu};
use bytemuck::{Pod, Zeroable};

/// Bytes je `Strand`, `Bend` und `Bead`
pub const STRAND: u64 = 24;
pub const BEND: u64 = 36;
pub const BEAD: u64 = 24;
/// Gezeichnete Haare, dann der Befehl für die Mesh-Shader
pub const ARGS: u64 = 16;
/// Kein Schattenbild
pub const NONE: u32 = u32::MAX;

/// Eine behaarte Fläche in diesem Bild
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HairGpu {
    pub verts: u64,
    pub idx: u64,
    pub now: u64,
    pub sums: u64,
    pub strands: u64,
    pub spots: u64,
    pub bends: u64,
    pub beads: u64,
    pub args: u64,
    pub g: GroomGpu,
    pub ball: [f32; 4],
    pub tris: u32,
    pub grown: u32,
    pub guides: u32,
    pub count: u32,
    pub segs: u32,
    pub wider: f32,
    pub scale: f32,
    pub thing: u32,
    pub material: u32,
    pub steps: u32,
    pub fresh: u32,
    pub sun: u32,
    pub mid: [f32; 3],
    pub reach: f32,
    pub focal: f32,
    pub room: u32,
    pub pad: u32,
}
impl HairGpu {
    /// Punkte aller Haare, die er zeichnen darf
    pub fn beads(&self) -> u64 {
        self.room as u64 * (self.segs as u64 + 1)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HairPush {
    pub f: u64,
    pub all: u64,
    pub n: u32,
    pub first: u32,
    pub count: u32,
    pub hzb: u32,
    pub hzb_size: [u32; 2],
    pub hzb_mips: u32,
    pub ids: u32,
    pub depth: u32,
    pub material: u32,
    pub sun_map: u32,
    pub sun_light: u32,
    pub dst: [u32; 5],
    pub pad: u32,
}
impl HairPush {
    /// `ids`: Bild der Haare, `sun_map`: Schattenbild
    pub fn new(x: &Ctx, all: u64, ids: u32, sun_map: u32) -> Self {
        let t = x.t;
        Self {
            f: x.f,
            all,
            n: 0,
            first: 0,
            count: 0,
            hzb: t.hzb.tex,
            hzb_size: [t.hzb.w(), t.hzb.h()],
            hzb_mips: t.hzb.mips,
            ids,
            depth: t.depth[x.cur].tex,
            material: t.material.tex,
            sun_map,
            sun_light: t.work[1][2].rw[0],
            dst: [t.albedo.rw[0], t.normal[x.cur].rw[0], t.material.rw[0], t.motion.rw[0], t.emissive.rw[0]],
            pad: 0,
        }
    }
}
