use super::cascades::Cascade;
use crate::{
    Instance,
    gpu_types::InstanceGpu,
    res::GpuMesh,
    view::{I_CLEAR, I_UNSEEN},
};
use glam::Vec3;
use skald_work::gather;
use std::sync::Arc;

const GRAIN: usize = 512;
const PRIME: u64 = 0x9e37_79b9_7f4a_7c15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Caster {
    pub thing: u32,
    pub stamp: u64,
    pub near: u8,
    pub mid: Vec3,
    pub r: f32,
}

pub struct Stage<'a> {
    pub meshes: &'a [GpuMesh],
    pub arrived: u64,
    pub things: &'a [Instance],
    pub table: &'a [InstanceGpu],
    pub eye: Vec3,
    pub fresh: bool,
}

pub fn casters(s: &Stage, all: &[Option<Cascade>]) -> Vec<Caster> {
    gather(s.things.len(), GRAIN, |r, out| out.extend(r.filter_map(|k| caster(s, all, k))))
}

fn caster(s: &Stage, all: &[Option<Cascade>], k: usize) -> Option<Caster> {
    let (i, row) = (&s.things[k], &s.table[k]);
    if !i.rt || i.dissolve >= 0.5 || row.flags & (I_CLEAR | I_UNSEEN) != 0 {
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
    (near != 0).then(|| Caster { thing: k as u32, stamp: stamp(i), near, mid, r })
}

pub fn stamp(i: &Instance) -> u64 {
    if i.skinned.is_some() || i.dissolve != 0.0 || i.xform != i.prev {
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
