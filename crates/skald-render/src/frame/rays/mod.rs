mod apart;
mod parts;

pub use parts::{Found, Look, One, mark};

use super::{bend::Movable, eye::Eye, figures::Skins, instances::Lists};
use crate::{
    Instance,
    gpu_types::{InstanceGpu, rows},
    res::{Resources, Skinned},
    view::{I_CLEAR, I_GLASS, I_MOVED, I_PIERCED, I_SHEER, I_UNSEEN},
};
use apart::Sheet;
use glam::{Mat4, Vec3};
use parts::roofs;
use skald_gpu::TlasInstance;
use skald_work::each_with;

pub const MAX_RAYS: usize = 65_536;
pub const MAX_CLEAR: usize = 4096;
const SHOWN: u8 = 64;
const VEIL: u32 = 4;
const GRAIN: usize = 128;

#[derive(Default)]
pub struct Rays {
    pub all: Vec<TlasInstance>,
    pub clear: Vec<TlasInstance>,
    pub movable: Vec<Movable>,
    sheets: Vec<Sheet>,
}
pub struct See {
    pub flags: u32,
    pub rt: bool,
    pub casts: bool,
    pub way: f32,
    pub rough: f32,
    pub thin: bool,
}
impl Rays {
    fn put(&mut self, x: &Mat4, row: u32, mask: u8, blas: u64, s: &See, whole: bool) {
        let x = bytemuck::cast(rows(x));
        let new = |mask, far| TlasInstance::new(x, row, mask, blas, far);
        if s.flags & I_GLASS == 0 {
            let open = s.thin || s.flags & I_PIERCED != 0;
            self.all.push(if open { new(mask, false).open() } else { new(mask, whole) });
            return;
        }
        let (pure, kinds) = (s.flags & I_CLEAR != 0, (s.flags >> 8 & 7) as u8);
        self.all.push(if pure || !s.casts {
            new(128 | if s.rt && kinds & 3 != 0 { roofs(s.flags) } else { 0 }, false)
        } else {
            new(mask | 128, false).open()
        });
        let shown = if s.flags & I_UNSEEN == 0 { SHOWN } else { 0 };
        let t = new(shown | if s.rt { kinds } else { 128 }, false);
        self.clear.push(if pure { t } else { t.open() });
    }
    fn size(&self) -> [usize; 2] {
        [self.all.len(), self.clear.len()]
    }
    fn lay(&mut self, s: Sheet, from: [usize; 2]) {
        self.sheets.extend((0..self.clear.len() - from[1]).map(|k| s.moved(from.map(|n| n + k))));
    }
    pub fn add(&mut self, from: &Self, by: u32) {
        let base = self.all.len();
        let size = self.size();
        self.sheets.extend(from.sheets.iter().map(|s| s.moved(size)));
        self.movable.extend(from.movable.iter().map(|m| Movable { at: m.at + base, row: m.row + by, ..*m }));
        let add = |to: &mut Vec<TlasInstance>, from: &[TlasInstance], most: usize| {
            let room = most.saturating_sub(to.len());
            to.extend(from.iter().take(room).map(|r| r.moved(by)));
        };
        add(&mut self.all, &from.all, MAX_RAYS);
        add(&mut self.clear, &from.clear, MAX_CLEAR);
    }
    pub fn clear(&mut self) {
        self.all.clear();
        self.clear.clear();
        self.movable.clear();
        self.sheets.clear();
    }
}

pub fn things(res: &mut Resources, eye: &Eye, things: &[Instance], skins: &Skins, lists: &mut Lists, n: u64) {
    let Lists { table, rays: out, found, .. } = lists;
    out.clear();
    found.resize_with(things.len().div_ceil(GRAIN), Found::default);
    let (look, skinned) = (Look::new(res, eye.pos), &res.skinned[..]);
    let mut work: Vec<(&mut Found, &mut [InstanceGpu])> = found.iter_mut().zip(table.chunks_mut(GRAIN)).collect();
    each_with(&mut work, 1, |c, (found, table)| {
        let from = c * GRAIN;
        for (k, (i, own)) in things[from..].iter().zip(table.iter_mut()).enumerate() {
            if i.skinned.is_none() {
                (own.rays, own.rt_first) = (0, 0);
            }
            thing(&look, i, (from + k) as u32, own, (skins, skinned), found);
        }
        found.tidy();
    });
    drop(work);
    for f in found {
        f.pour(table, out);
        mark(res, &f.used, &f.wants, n);
        f.used.clear();
        f.wants.clear();
    }
    apart::apart(out, eye.pos);
}

pub fn rough(detail: f32) -> f32 {
    if detail.is_finite() { 1.0 / detail.clamp(0.01, 1.0) } else { 1.0 }
}
fn thing(l: &Look, i: &Instance, k: u32, own: &mut InstanceGpu, figures: (&Skins, &[Skinned]), out: &mut Found) {
    let (scale, flags, casts) = (own.scale, own.flags, i.rt && i.dissolve < 0.5);
    if !(casts || flags & I_GLASS != 0 && i.dissolve < 1.0) {
        return;
    }
    if scale <= 1e-6 {
        return;
    }
    let at = i.spot(l.eye).map_or(i.xform.w_axis.truncate(), |o| o.0);
    let (way, rough) = (l.way(i.mesh, at, scale), rough(i.rt_detail));
    let thin = i.dissolve < 0.0 && flags & I_SHEER == 0;
    let see = See { flags, rt: i.rt, casts, way, rough, thin };
    if let Some(s) = i.skinned {
        let f = &figures.1[s as usize];
        if figures.0[&s].count == 0 {
            return;
        }
        let blas = if figures.0[&s].near { f.near.as_ref() } else { f.far.as_ref() };
        if let Some(blas) = blas {
            if flags & I_MOVED != 0 {
                let (m, near) = (&l.meshes[i.mesh as usize], figures.0[&s].near);
                let first = m.info.rt_far;
                let (part, tris) = if near { (u32::MAX, first) } else { (u32::MAX - 1, m.rt_all - first) };
                let (anchor, at) = (i.origin.map_or(Vec3::ZERO, |o| o.0), out.own.all.len());
                out.own.movable.push(Movable {
                    at,
                    row: k,
                    who: i.id,
                    mesh: i.mesh,
                    part,
                    tris,
                    anchor,
                    place: anchor,
                });
            }
            out.own.put(&i.xform, k, 1 | 16, blas.addr, &see, l.is_whole(way, 0.0));
        }
        return;
    }
    let m = &l.meshes[i.mesh as usize];
    if let Some(b) = &m.blas {
        let far = l.is_whole(l.way(i.mesh, i.xform.w_axis.truncate(), scale), 0.0);
        out.own.all.push(TlasInstance::new(bytemuck::cast(rows(&i.xform)), k, 1 | 8 | 32 | 64, b.addr, far));
        return;
    }
    if m.gpu.sphere[3] * scale > 0.004 * (i.xform.w_axis.truncate().distance(l.eye) - 4.0) {
        let one = One { mesh: i.mesh, x: i.xform, scale, row: k, who: i.id, see };
        let kinds = flags >> 8 & 7;
        let sheet = if flags & I_GLASS != 0 { Sheet::of(k, kinds == VEIL, (m.min, m.max), &i.xform) } else { None };
        out.parts(l, &one, own, sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::I_LEAKS;
    use crate::frame::raster::tests::{number, text};
    #[test]
    fn hidden_glass_is_missing_for_the_eye_and_there_for_every_other_ray() {
        let mut r = Rays::default();
        for (row, hidden) in [(0, 0), (1, I_UNSEEN)] {
            for (flags, rt) in [(I_GLASS | I_CLEAR | 2 << 8, true), (I_GLASS | 4 << 8, false)] {
                let s = See { flags: flags | hidden, rt, casts: rt, way: 0.0, rough: 1.0, thin: false };
                r.put(&Mat4::IDENTITY, row, 1, 7, &s, false);
            }
        }
        let masks: Vec<u32> = r.clear.iter().map(|t| t.id_mask >> 24).collect();
        assert_eq!(masks, [2 | 64, 128 | 64, 2, 128]);
        assert_eq!(r.all[..2].iter().map(|t| t.id_mask >> 24).collect::<Vec<_>>(), [128 | 32, 128]);
        assert_eq!([0, I_UNSEEN, I_LEAKS].map(roofs), [32, 32, 0], "what a camera hides still keeps the rain off");
        assert_eq!(number(&text("common_clear.slang").unwrap(), "SHOWN"), SHOWN as u32);
    }
    #[test]
    fn a_coarser_thing_may_be_that_much_further_off() {
        assert_eq!([1.0, 0.05, 0.1].map(super::rough), [1.0, 20.0, 10.0]);
        assert_eq!([3.0, 0.0, -1.0, f32::NAN].map(super::rough), [1.0, 100.0, 100.0, 1.0]);
    }
}
