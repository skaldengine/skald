use super::{
    BLOCK,
    kinds::{bare, widest},
    next,
    store::{FieldGpu, KindGpu},
};
use crate::{
    own::{Owned, flags},
    res::Resources,
    view::{I_CUT, I_MOVED, I_OWN, I_PIERCED},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd};
use std::{collections::BTreeMap, sync::Arc};

pub const MOST_WALKERS: usize = 1 << 17;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Walker {
    a: [f32; 3],
    phase: f32,
    b: [f32; 3],
    pace: f32,
    yaw: [i16; 2],
    scale: f32,
    gait: u16,
    variation: u16,
    tint: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Gait {
    pub first: u32,
    pub count: u32,
    pub rate: f32,
    pub pad: u32,
}
#[derive(Clone, Debug, Default)]
pub struct Dress {
    pub model: String,
    pub paint: Option<Arc<BTreeMap<String, String>>>,
}
pub type Spot = (Vec3, f32);
impl Walker {
    pub fn new(a: Spot, b: Spot, scale: f32, gait: usize, phase: (f32, f32)) -> Self {
        let yaw = |d: f32| (d / 360.0 * 65536.0).round() as i64 as i16;
        Self {
            a: a.0.into(),
            phase: phase.0.rem_euclid(1.0),
            b: b.0.into(),
            pace: phase.1,
            yaw: [yaw(a.1), yaw(b.1)],
            scale,
            gait: gait as u16,
            variation: u16::MAX / 2,
            tint: 0,
        }
    }
    pub fn looks(mut self, variation: f32, tint: Option<[f32; 3]>) -> Self {
        self.variation = (variation.clamp(0.0, 1.0) * 65535.0).round() as u16;
        self.tint = tint.map_or(0, |t| crate::view::rgba(t, 1.0));
        self
    }
    fn ball(some: &[Self], reach: f32) -> [f32; 4] {
        let ends = || some.iter().flat_map(|w| [Vec3::from(w.a), Vec3::from(w.b)]);
        let (lo, hi) = ends().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let c = (lo + hi) * 0.5;
        let far = |w: &Self| {
            let (a, b) = (Vec3::from(w.a), Vec3::from(w.b));
            c.distance(a).max(c.distance(b)) + a.distance(b) + reach * w.scale
        };
        [c.x, c.y, c.z, some.iter().map(far).fold(0.0, f32::max) * 1.0001]
    }
}
#[derive(Clone, Debug, Default)]
pub struct Crowd {
    walkers: Arc<Vec<Walker>>,
    blocks: Arc<Vec<[f32; 4]>>,
    gaits: Arc<Vec<Gait>>,
    models: Arc<Vec<Dress>>,
    version: u64,
    looks: u64,
    part: f32,
    was: f32,
    time: f32,
}
impl Crowd {
    pub fn new(gaits: Vec<Gait>, models: Vec<Dress>) -> Self {
        Self { gaits: gaits.into(), models: models.into(), looks: next(), ..Default::default() }
    }
    pub fn fill(&mut self, walkers: Vec<Walker>, reach: f32) {
        self.blocks = walkers.chunks(BLOCK).map(|w| Walker::ball(w, reach)).collect::<Vec<_>>().into();
        (self.walkers, self.version) = (walkers.into(), next());
    }
    pub fn at(&self, part: f32, was: f32, time: f32) -> Self {
        Self { part, was, time, ..self.clone() }
    }
    pub(crate) fn dresses(&self) -> &[Dress] {
        &self.models
    }
    pub fn len(&self) -> usize {
        self.walkers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.walkers.is_empty()
    }
}

pub(super) struct Herd {
    buf: Buffer,
    room: usize,
    version: u64,
    kinds: Vec<KindGpu>,
    paints: Vec<u32>,
    key: (u64, u64, u32),
}
impl Herd {
    pub fn follow(slot: &mut Option<Self>, cmd: &Cmd, res: &Resources, c: Option<&Crowd>) -> Result<Option<FieldGpu>> {
        let Some(c) = c.filter(|c| !c.is_empty()) else {
            *slot = None;
            return Ok(None);
        };
        if slot.as_ref().is_none_or(|h| h.room < c.len()) {
            let room = c.len().next_power_of_two().max(1024);
            let size = room * size_of::<Walker>() + room / BLOCK * size_of::<[f32; 4]>();
            let buf = res.gpu.gpu_buffer("crowd", size as u64)?;
            *slot = Some(Self { buf, room, version: 0, kinds: vec![], paints: vec![], key: (0, 0, 0) });
        }
        let Some(h) = slot else { return Ok(None) };
        let blocks = (h.room * size_of::<Walker>()) as u64;
        if h.version != c.version {
            cmd.barrier();
            cmd.upload(&h.buf, 0, &c.walkers);
            cmd.upload(&h.buf, blocks, &c.blocks);
            cmd.barrier();
            h.version = c.version;
        }
        let key = (c.looks, res.moves(), res.looks());
        if h.key != key {
            h.paints.clear();
            h.kinds = c.models.iter().map(|d| kind(res, d, &mut h.paints)).collect();
            h.key = key;
        }
        Ok(Some(FieldGpu {
            blocks: h.buf.addr + blocks,
            kinds: cmd.data(&h.kinds),
            count: c.len() as u32,
            block_count: c.blocks.len() as u32,
            walkers: h.buf.addr,
            gaits: cmd.data(&c.gaits),
            part: c.part,
            was: c.was,
            time: c.time,
            reach: widest(&h.kinds),
            paints: if h.paints.is_empty() { 0 } else { cmd.data(&h.paints) },
            ..Zeroable::zeroed()
        }))
    }
}
pub(super) fn owned(res: &Resources, d: &Dress) -> Owned {
    let m = res.mesh_ids.get(&d.model).map(|i| &res.meshes[*i as usize]);
    m.map_or_else(Default::default, |m| res.owned(res.worn(&m.material_names, d.paint.as_deref())))
}
fn kind(res: &Resources, d: &Dress, paints: &mut Vec<u32>) -> KindGpu {
    let mut k = bare(res, &d.model);
    if let (Some(p), Some(m)) = (&d.paint, res.meshes.get(k.mesh as usize)) {
        k.paint = paints.len() as u32 + 1;
        let own = owned(res, d);
        k.flags = k.flags & !(I_OWN | I_MOVED | I_PIERCED) | I_CUT | flags(own);
        k.reach = own.reach;
        paints.extend(res.painted(&m.material_names, p));
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_walker_fits_its_shader() {
        assert_eq!((size_of::<Walker>(), size_of::<Gait>(), size_of::<FieldGpu>()), (48, 16, 112));
        let w = Walker::new((Vec3::X, -90.0), (Vec3::Z, 450.0), 1.0, 3, (-0.25, 0.5));
        assert_eq!((w.yaw, w.phase), ([-16384, 16384], 0.75));
    }
    #[test]
    fn a_block_covers_both_ends() {
        let at = |i: usize| Vec3::new((i * 97 % 300) as f32, 0.0, (i * 31 % 200) as f32);
        let all: Vec<_> =
            (0..200).map(|i| Walker::new((at(i), 0.0), (at(i) + Vec3::X * 0.4, 0.0), 1.1, 0, (0.0, 0.0))).collect();
        let mut c = Crowd::new(vec![], vec![]);
        c.fill(all, 2.0);
        assert_eq!((c.len(), c.blocks.len()), (200, 4));
        for (b, some) in c.blocks.iter().zip(c.walkers.chunks(BLOCK)) {
            let d = |p: [f32; 3]| Vec3::from_slice(b).distance(p.into()) + 2.2;
            assert!(some.iter().all(|w| d(w.a).max(d(w.b)) <= b[3] * 1.001));
        }
    }
}
