use super::{
    beside::{Beside, Of},
    decals,
    figures::Skins,
    rays::{Found, Rays},
    steady::{Steady, plain},
};
use crate::{
    Camera, I_TERRAIN, Instance, View,
    gpu_types::{InstanceGpu, rows},
    land::LandGpu,
    own::{Rows, flags as own_flags},
    res::{Clear, GpuMesh, Once, Resources, painted},
    view::{DECALS_AT, I_CLEAR, I_CUT, I_GLASS, I_HOLES, I_LAND, I_OWN, I_STICKER, I_UNSEEN, I_WIND, stretched},
};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use skald_gpu::Cmd;
use skald_work::{each_with, gather};
use std::{collections::HashMap, sync::Arc};

pub(super) const GRAIN: usize = 256;
const STUCK: u8 = 1;
const FLESH: u8 = 2;
const THIN: u8 = 4;

pub struct Scene<'a> {
    pub things: &'a [Instance],
    pub table: &'a [InstanceGpu],
}

#[derive(Default)]
pub(crate) struct Lists {
    pub table: Vec<InstanceGpu>,
    pub rays: Rays,
    pub found: Vec<Found>,
    pub beside: Beside,
    pub steady: Steady,
}

pub struct About {
    pub stuck: bool,
    pub flesh: bool,
    pub thin: bool,
}

pub fn table(
    lists: &mut Lists,
    cmd: &Cmd,
    res: &Resources,
    v: &View,
    things: &[Instance],
    skins: &Skins,
    own: &Rows,
) -> Result<About> {
    let (Lists { table: into, beside, steady, .. }, c) = (lists, &v.cam);
    let (meshes, skinned) = (&res.meshes, &res.skinned);
    let mut paints = Paints { meshes, asked: Once::default(), base: 0, known: HashMap::new() };
    let mut stickers = HashMap::new();
    beside.begin();
    let land = v.land.as_ref().map(|l| beside.put(Of::Land, &[LandGpu::new(l, res, v.growth.as_ref())]));
    painted(things).into_iter().for_each(|i| paints.add(beside, res, i));
    for d in gather(things.len(), GRAIN * 4, |r, out| out.extend(things[r].iter().filter_map(|i| i.decals.as_ref()))) {
        let who = Arc::as_ptr(d) as usize;
        stickers.entry(who).or_insert_with(|| {
            let list = decals::on_thing(res, d);
            (beside.put(Of::Stickers(who), &list), list.len() as u32)
        });
    }
    let base = beside.settle(cmd)?;
    paints.base = base;
    let land = land.map_or(0, |at| base + at);
    let pool = res.pool.as_ref().map_or(0, |b| b.addr);
    let entry = |i: &Instance| {
        let m = &meshes[i.mesh as usize];
        let skin = i.skinned.map(|s| &skins[&s]);
        let mine = own.owned(i);
        let (at, stuck) = i.decals.as_ref().map_or((0, 0), |d| stickers[&(Arc::as_ptr(d) as usize)]);
        let decals = if stuck > 0 { base + at } else { 0 };
        InstanceGpu {
            m: rows(&i.xform),
            p: rows(&i.prev),
            skinned: skin.map_or(0, |s| pool + s.at),
            mesh: i.mesh,
            flags: flags(i, m, c)
                | see(paints.clear(i))
                | stuck << DECALS_AT
                | own_flags(mine)
                | if skin.is_none() { stretched(&i.xform) } else { 0 }
                | if own.land && i.flags & I_LAND != 0 { I_OWN } else { 0 }
                | if skin.is_some_and(|s| !s.seen) { I_UNSEEN } else { 0 },
            scale: i.origin.map_or_else(|| stretch(i), |o| o.1),
            snow: i.snow,
            glow: i.glow,
            variation: i.variation,
            tint: i.tint,
            lod_bias: skin.map_or(i.lod_bias, |s| s.error[1]),
            dissolve: i.dissolve,
            materials: if i.flags & I_LAND != 0 { land } else { paints.table(i) },
            rt_first: skin.map_or(0, |s| if s.near { 0 } else { m.info.rt_far }),
            lod_error: skin.map_or(0.0, |s| s.error[0]),
            decals,
            channels: i.channels as u32,
            wet: i.wet,
            face: i.skinned.and_then(|s| skinned[s as usize].face.as_ref()).map_or(0, |f| f.at),
            rays: 0,
            scars: i.scars,
            lift: skin.map_or(0.0, |s| s.lift),
            own: own.list(i),
            reach: mine.reach,
            dirt: dirt(i.dirt),
            origin: i.spot(c.pos).map_or([0.0; 4], |o| {
                let p = if !i.body.is_empty() { o.0 - m.center * o.1 } else { o.0 };
                [p.x, p.y, p.z, o.1]
            }),
        }
    };
    into.resize(things.len(), InstanceGpu::zeroed());
    let before = steady.turn(res, c, (&v.still, own.strange), things.len());
    let mut work: Vec<_> = into.chunks_mut(GRAIN).zip(&mut steady.notes).collect();
    each_with(&mut work, 1, |c, (rows, note)| {
        if before.stays(&v.still, c, rows.len(), **note) {
            return;
        }
        let own = &things[c * GRAIN..][..rows.len()];
        **note = plain(own);
        for (i, row) in own.iter().zip(rows.iter_mut()) {
            *row = entry(i);
            let stuck = row.flags >> DECALS_AT & 31 != 0 && i.is_marked();
            let bits = [(stuck, STUCK), (meshes[row.mesh as usize].flesh, FLESH), (row.dissolve < 0.0, THIN)];
            **note |= bits.iter().filter(|b| b.0).fold(0, |a, b| a | b.1);
        }
    });
    let notes = steady.notes.iter().fold(0, |a, n| a | n);
    Ok(About { stuck: notes & STUCK != 0, flesh: notes & FLESH != 0, thin: notes & THIN != 0 })
}

fn flags(i: &Instance, m: &GpuMesh, c: &Camera) -> u32 {
    let far = if i.flags & I_WIND != 0 { c.see_through.max(c.see_plants) } else { c.see_through };
    let near = || {
        i.skinned.is_none()
            && i.flags & I_TERRAIN == 0
            && i.xform.transform_point3(Vec3::from_slice(&m.gpu.sphere[..3])).distance(c.pos)
                - m.gpu.sphere[3] * i.xform.x_axis.truncate().length()
                < far.max(6.0)
    };
    i.flags
        | if i.dissolve != 0.0 || far > 0.0 && near() { I_HOLES } else { 0 }
        | if m.cut || i.paint.is_some() { I_CUT } else { 0 }
        | if m.sticks { I_STICKER } else { 0 }
}

pub(crate) fn see(c: Clear) -> u32 {
    if c.kinds == 0 { 0 } else { I_GLASS | c.kinds << 8 | if c.pure() { I_CLEAR } else { 0 } }
}

fn dirt([r, g, b, a]: [f32; 4]) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if byte(a) == 0 {
        0
    } else {
        u32::from_le_bytes([byte(r.max(0.0).sqrt()), byte(g.max(0.0).sqrt()), byte(b.max(0.0).sqrt()), byte(a)])
    }
}

fn stretch(i: &Instance) -> f32 {
    let [x, y, z] = [i.xform.x_axis, i.xform.y_axis, i.xform.z_axis].map(|a| a.truncate().length());
    x.max(y).max(z)
}

struct Paints<'a> {
    meshes: &'a [GpuMesh],
    asked: Once,
    base: u64,
    known: HashMap<(u32, usize), (u64, Clear)>,
}
impl Paints<'_> {
    fn add(&mut self, to: &mut Beside, res: &Resources, i: &Instance) {
        let Some(p) = &i.paint else { return };
        if self.asked.is_new(i.mesh, p) {
            let names = &self.meshes[i.mesh as usize].material_names;
            let who = Arc::as_ptr(p) as usize;
            let table = to.put(Of::Paint(i.mesh, who), &res.painted(names, p));
            let clear = res.clear(names.iter().map(|n| p.get(n).unwrap_or(n)));
            self.known.insert((i.mesh, who), (table, clear));
        }
    }
    fn clear(&self, i: &Instance) -> Clear {
        match &i.paint {
            Some(p) => self.known[&(i.mesh, Arc::as_ptr(p) as usize)].1,
            None => self.meshes[i.mesh as usize].clear,
        }
    }
    fn table(&self, i: &Instance) -> u64 {
        match &i.paint {
            Some(p) => self.base + self.known[&(i.mesh, Arc::as_ptr(p) as usize)].0,
            None => self.meshes[i.mesh as usize].gpu.materials,
        }
    }
}
