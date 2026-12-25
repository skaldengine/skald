use super::{super::pipes::F16, bed::Bed};
use crate::{View, water};
use anyhow::Result;
use glam::{Vec2, Vec3};
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, vk};

pub const SPRAY: u32 = 14_000;
pub const RINGS: u32 = 512;
pub const RING_SIZE: f32 = 40.0;

pub struct Lake {
    pub bed: Bed,
    pub h0: Buffer,
    pub work: Vec<[Image; 2]>,
    pub maps: Vec<[Image; 2]>,
    pub rings: [Image; 2],
    pub ring_corner: Vec2,
    slip: Vec2,
    moved: Vec2,
    fresh: bool,
    age: u32,
    pub river: Current,
}
pub struct Current {
    pub ground: [Image; 2],
    pub at: usize,
    pub flow: [Image; 2],
    pub press: [Image; 2],
    pub hit: [Image; 2],
    pub spray: Buffer,
}
pub struct Fields {
    h0: Buffer,
    work: Vec<[Image; 2]>,
    maps: Vec<[Image; 2]>,
    rings: [Image; 2],
    river: Current,
}

pub struct Window {
    pub corner: Vec2,
    pub shift: [f32; 2],
    pub moved: Vec2,
    pub fresh: bool,
    pub age: u32,
}
pub const CELL: f32 = RING_SIZE / RINGS as f32;

impl std::ops::Deref for Lake {
    type Target = Bed;
    fn deref(&self) -> &Bed {
        &self.bed
    }
}
impl Lake {
    pub fn new(bed: Bed, Fields { h0, work, maps, rings, river }: Fields) -> Self {
        let zero = Vec2::ZERO;
        Self { bed, h0, work, maps, rings, river, ring_corner: zero, slip: zero, moved: zero, fresh: true, age: 0 }
    }
    pub fn refill(&mut self, g: &Gpu, bed: Bed) {
        std::mem::replace(&mut self.bed, bed).free(g);
    }
    pub fn shift(&mut self, by: Vec2) {
        self.slip = (self.slip + by).rem_euclid(Vec2::splat(CELL * 8.0));
        self.ring_corner += by;
        self.moved += by;
    }

    pub fn follow(&mut self, v: &View) -> Window {
        let c = &v.cam;
        let look = c.pos + (c.target - c.pos).normalize_or(Vec3::NEG_Z) * RING_SIZE * 0.35;
        let to = Vec2::new(look.x, look.z) - RING_SIZE * 0.5 - self.slip;
        let corner = (to / CELL / 8.0).round() * 8.0 * CELL + self.slip;
        let new = self.fresh || v.cut;
        let shift = if new { [1e4; 2] } else { ((corner - self.ring_corner) / CELL).round().to_array() };
        let fresh = new || shift[0].abs().max(shift[1].abs()) > RINGS as f32 * 0.5;
        (self.ring_corner, self.fresh) = (corner, false);
        self.age = if fresh { 0 } else { self.age.wrapping_add(1) };
        Window { corner, shift, moved: std::mem::take(&mut self.moved), fresh, age: self.age }
    }
}

impl Fields {
    pub fn new(g: &Gpu) -> Result<Self> {
        let n = water::WAVE_N as u32;
        let pair = |name: &str, f, n: u32, mips: u32| -> Result<[Image; 2]> {
            let one = || g.image(&ImageDesc::d2(name, f, n, n).mips(mips).storage());
            Ok([one()?, one()?])
        };
        let river = Current {
            ground: pair("river ground", F16, RINGS, 1)?,
            at: 0,
            flow: pair("river flow", F16, RINGS, 1)?,
            press: pair("river pressure", vk::Format::R32G32_SFLOAT, RINGS, 1)?,
            hit: pair("river impact", vk::Format::R16_SFLOAT, RINGS, 10)?,
            spray: g.buffer_with("spray", &vec![0f32; SPRAY as usize * 12])?,
        };
        let three = |name: &str, f, mips: u32| (0..3).map(|_| pair(name, f, n, mips)).collect::<Result<Vec<_>>>();
        Ok(Self {
            h0: g.buffer_with("wave start", &water::spectrum().concat())?,
            work: three("wave work", vk::Format::R32G32B32A32_SFLOAT, 1)?,
            maps: three("waves", F16, 9)?,
            rings: pair("rings", vk::Format::R16G16_SFLOAT, RINGS, 1)?,
            river,
        })
    }
}
