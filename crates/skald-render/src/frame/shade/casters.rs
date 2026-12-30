use super::{cascades::Cascade, lamps::LampShadows};
use crate::{
    Instance,
    gpu_types::InstanceGpu,
    lamps::LightGpu,
    res::GpuMesh,
    view::{I_CLEAR, I_LAND, I_SHEER, I_UNSEEN},
};
use glam::Vec3;
use skald_work::gather;
use std::sync::Arc;

const GRAIN: usize = 512;
pub const THINGS: u32 = 20;
pub const MOST_THINGS: usize = 1 << THINGS;
const PRIME: u64 = 0x9e37_79b9_7f4a_7c15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Caster {
    pub thing: u32,
    pub stamp: u64,
    pub near: u8,
    pub lamps: u32,
    pub mid: Vec3,
    pub r: f32,
    pub land: bool,
}

pub struct Stage<'a> {
    pub meshes: &'a [GpuMesh],
    pub arrived: u64,
    pub things: &'a [Instance],
    pub table: &'a [InstanceGpu],
    pub eye: Vec3,
    pub look: Vec3,
    pub fresh: bool,
    pub lamps: &'a [LightGpu],
}

pub fn casters(s: &Stage, all: &[Option<Cascade>], lamps: &LampShadows) -> Vec<Caster> {
    let most = s.things.len().min(MOST_THINGS);
    gather(most, GRAIN, |r, out| out.extend(r.filter_map(|k| caster(s, all, lamps, k))))
}

pub fn casts(i: &Instance, flags: u32) -> bool {
    let posed = i.skinned.is_none() || flags & I_UNSEEN == 0;
    i.rt && i.dissolve < 0.5 && flags & I_CLEAR == 0 && posed
}

fn caster(s: &Stage, all: &[Option<Cascade>], lamps: &LampShadows, k: usize) -> Option<Caster> {
    let (i, row) = (&s.things[k], &s.table[k]);
    if !casts(i, row.flags) {
        return None;
    }
    let m = &s.meshes[i.mesh as usize];
    let (mid, r) = match i.skinned.and(i.spot(s.eye)) {
        Some((pos, scale)) => (pos, (m.radius + m.center.length()) * scale * 1.3),
        None => (i.xform.transform_point3(m.center), m.radius * row.scale),
    };
    let near = all
        .iter()
        .enumerate()
        .fold(0, |bits, (nr, c)| bits | (c.as_ref().is_some_and(|c| c.fit.meets(mid, r)) as u8) << nr);
    let lamps = match lamps.near(mid, r) {
        near if near != 0 && i.skinned.is_none() => lamps.darkened_by(near, &i.xform, [m.min, m.max]),
        near => near,
    };
    let land = i.flags & I_LAND != 0;
    (near != 0 || lamps != 0).then(|| Caster { thing: k as u32, stamp: stamp(i), near, lamps, mid, r, land })
}

pub fn stamp(i: &Instance) -> u64 {
    let whole = i.dissolve == 0.0 || i.flags & I_SHEER != 0;
    if i.skinned.is_some() || !whole || i.xform != i.prev {
        return 0;
    }
    let paint = i.paint.as_ref().map_or(0, |p| Arc::as_ptr(p) as usize as u64);
    let own = [i.mesh as u64, i.flags as u64, i.lod_bias.to_bits() as u64, paint];
    let place = i.xform.to_cols_array();
    let pairs = place.chunks_exact(2).map(|p| (p[0].to_bits() as u64) << 32 | p[1].to_bits() as u64);
    let mix = |h: u64, n: u64| (h ^ n).wrapping_mul(PRIME).rotate_left(29);
    let h = own.into_iter().chain(pairs).fold(PRIME, mix);
    (h ^ h >> 31) | 1
}
