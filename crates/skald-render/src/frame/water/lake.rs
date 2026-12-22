//! Was die Gewässer einer Szene auf der Karte belegen: Netze, Karte des Wasserstands, Wellen- und Strömungsfelder.
use super::super::pipes::F16;
use crate::{
    View,
    water::{self, WaterGpu, WaterSet},
};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::{Vec2, Vec3};
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, vk};
use std::sync::Arc;

pub const SPRAY: u32 = 14_000;
/// Das Fenster für Strömung und Ringe: Zellen und Meter je Kante
pub const RINGS: u32 = 512;
pub const RING_SIZE: f32 = 40.0;

/// Netze der aktuellen Szene und die Felder, die auch die nächste noch brauchen kann
pub struct Lake {
    pub set: Arc<WaterSet>,
    pub h0: Buffer,
    pub work: Vec<[Image; 2]>,
    pub maps: Vec<[Image; 2]>,
    pub rings: [Image; 2],
    pub ring_corner: Vec2,
    fresh: bool,
    verts: Vec<Option<Buffer>>,
    pub list: Buffer,
    pub counts: Vec<u32>,
    pub map: Image,
    pub flow: Image,
    pub falls: Buffer,
    pub falls_n: u32,
    pub river: Current,
}
/// Strömung um Hindernisse, im selben Fenster wie die Wellenringe
pub struct Current {
    pub ground: [Image; 2],
    pub at: usize,
    pub flow: [Image; 2],
    pub press: [Image; 2],
    pub hit: [Image; 2],
    pub spray: Buffer,
}
/// Felder, die nicht von der Szene abhängen
pub struct Fields {
    h0: Buffer,
    work: Vec<[Image; 2]>,
    maps: Vec<[Image; 2]>,
    rings: [Image; 2],
    river: Current,
}

/// Das Fenster dieses Bildes. Es wandert in ganzen Zellen mit der Kamera.
pub struct Window {
    pub corner: Vec2,
    /// Zellen seit dem letzten Bild
    pub shift: [f32; 2],
    /// Inhalt verwerfen
    pub fresh: bool,
}
pub const CELL: f32 = RING_SIZE / RINGS as f32;

impl Lake {
    pub fn new(g: &Gpu, set: &Arc<WaterSet>, fields: Option<Fields>) -> Result<Self> {
        let Fields { h0, work, maps, rings, river } = fields.map_or_else(|| Fields::new(g), Ok)?;
        let mut verts = vec![];
        let mut counts = vec![];
        let mut list = vec![];
        for w in &set.list {
            let b = w.band();
            let buf = if b.is_empty() { None } else { Some(g.buffer_with("river", &b)?) };
            let q = w.gpu(buf.as_ref().map_or(0, |b| b.addr), b.len());
            counts.push((q.cols - 1) * (q.rows - 1) * 6);
            list.push(q);
            verts.push(buf);
        }
        if list.is_empty() {
            list.push(WaterGpu::zeroed());
        }
        let n = set.n.max(1) as u32;
        let level: Vec<f32> = if set.map.is_empty() { vec![water::DRY] } else { set.map.iter().map(|v| v.y).collect() };
        let map = g.image(&ImageDesc::d2("water level", vk::Format::R32_SFLOAT, n, n))?;
        g.fill_image(&map, bytemuck::cast_slice(&level), &[0])?;
        let speed: Vec<[f32; 2]> =
            if set.map.is_empty() { vec![[0.0; 2]] } else { set.map.iter().map(|v| [v.x, v.z]).collect() };
        let flow = g.image(&ImageDesc::d2("water speed", vk::Format::R32G32_SFLOAT, n, n))?;
        g.fill_image(&flow, bytemuck::cast_slice(&speed), &[0])?;
        let mut falls: Vec<_> = set.list.iter().flat_map(|w| w.falls()).collect();
        falls.truncate(12);
        let falls_n = falls.len() as u32;
        falls.resize(falls.len().max(1), water::Fall::zeroed());
        let falls = g.buffer_with("falls", &falls)?;
        Ok(Self {
            flow,
            falls,
            falls_n,
            river,
            set: set.clone(),
            h0,
            work,
            maps,
            rings,
            ring_corner: Vec2::ZERO,
            fresh: true,
            verts,
            list: g.buffer_with("waters", &list)?,
            counts,
            map,
        })
    }

    /// Wegwerfen, was zur alten Szene gehört.
    pub fn free(mut self, g: &Gpu) -> Fields {
        self.verts.drain(..).flatten().for_each(|b| g.destroy_buffer(b));
        g.destroy_buffer(self.list);
        g.destroy_image(self.map);
        g.destroy_image(self.flow);
        g.destroy_buffer(self.falls);
        Fields { h0: self.h0, work: self.work, maps: self.maps, rings: self.rings, river: self.river }
    }

    /// Fenster vor die Kamera schieben.
    pub fn follow(&mut self, v: &View) -> Window {
        let c = &v.cam;
        let look = c.pos + (c.target - c.pos).normalize_or(Vec3::NEG_Z) * RING_SIZE * 0.35;
        let corner = ((Vec2::new(look.x, look.z) - RING_SIZE * 0.5) / CELL / 8.0).round() * 8.0 * CELL;
        let new = self.fresh || v.cut;
        let shift = if new { [1e4; 2] } else { ((corner - self.ring_corner) / CELL).to_array() };
        let fresh = new || shift[0].abs().max(shift[1].abs()) > RINGS as f32 * 0.5;
        (self.ring_corner, self.fresh) = (corner, false);
        Window { corner, shift, fresh }
    }
}

impl Fields {
    fn new(g: &Gpu) -> Result<Self> {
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
