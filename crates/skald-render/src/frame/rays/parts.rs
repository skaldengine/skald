use super::{super::bend::Movable, Rays, See, apart::Sheet};
use crate::{
    I_LEAKS, I_TERRAIN, I_WIND,
    gpu_types::InstanceGpu,
    res::{
        GpuMesh, Resources,
        rays::{choose, error_of},
    },
    view::{I_GLASS, I_MOVED, I_UNSEEN},
};
use glam::{Mat4, Vec3};

const EXACT: f32 = 14.0;
const SMALL: f32 = 150.0;
const COARSE: f32 = 0.4;
const FINE: f32 = 0.2;
const ROOFS: u8 = 32;

#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub meshes: &'a [GpuMesh],
    pub eye: Vec3,
    pub rough: f32,
    pub whole: bool,
}
impl<'a> Look<'a> {
    pub fn new(res: &'a Resources, eye: Vec3) -> Self {
        Self { meshes: &res.meshes, eye, rough: res.stream.rough(), whole: !res.exact_leaves }
    }
    pub fn way(&self, mesh: u32, at: Vec3, scale: f32) -> f32 {
        at.distance(self.eye) - self.meshes[mesh as usize].gpu.sphere[3] * scale
    }
    pub fn is_whole(&self, way: f32, card: f32) -> bool {
        self.whole && way > EXACT.max(card * SMALL)
    }
}
pub struct One {
    pub mesh: u32,
    pub x: Mat4,
    pub scale: f32,
    pub row: u32,
    pub who: u32,
    pub see: See,
}
#[derive(Default)]
pub struct Found {
    pub(super) own: Rays,
    rows: Vec<InstanceGpu>,
    more: Rays,
    pub used: Vec<(u32, u32)>,
    pub wants: Vec<(u32, u32, f32)>,
}
impl Found {
    pub fn parts(&mut self, l: &Look, o: &One, own: &mut InstanceGpu, sheet: Option<Sheet>) {
        let m = &l.meshes[o.mesh as usize];
        let from = self.used.len();
        let sizes = [self.own.size(), self.more.size()];
        let (used, wants) = (&mut self.used, &mut self.wants);
        let rough = l.rough * if o.see.flags & I_GLASS != 0 { FINE } else { o.see.rough };
        choose(m, &o.x, o.scale, l.eye, rough, &mut |p| used.push((o.mesh, p)), &mut |p, w| {
            wants.push((o.mesh, p, w));
        });
        let (wind, terrain) = (o.see.flags & I_WIND != 0, o.see.flags & I_TERRAIN != 0);
        let mask = 1 | roofs(o.see.flags) | if wind { 0 } else { 8 } | if terrain { 64 } else { 0 };
        for (_, p) in &self.used[from..] {
            let Some(r) = &m.rays[*p as usize].ray else { continue };
            let mut x = o.x;
            let card = m.model.as_ref().map_or(0.0, |m| m.parts[*p as usize].card);
            let whole = l.is_whole(o.see.way, card * o.scale);
            let error = m.model.as_ref().map_or(0.0, |m| error_of(m, *p));
            if terrain || error > COARSE {
                x.w_axis.y -= error;
            }
            let movable = |at: usize, row: u32| Movable {
                at,
                row,
                who: o.who,
                mesh: o.mesh,
                part: *p,
                tris: m.model.as_ref().map_or(0, |m| m.parts[*p as usize].tris),
                anchor: o.x.w_axis.truncate(),
                place: x.w_axis.truncate(),
            };
            let moves = o.see.flags & I_MOVED != 0 && o.who != 0;
            if own.rays == 0 {
                (own.rays, own.rt_first) = (r.data.addr, 0);
                self.own.movable.extend(moves.then(|| movable(self.own.all.len(), o.row)));
                self.own.put(&x, o.row, mask, r.blas.addr, &o.see, whole);
                continue;
            }
            let row = self.rows.len() as u32;
            let rt_first = row.wrapping_sub(o.row);
            self.rows.push(InstanceGpu { flags: own.flags | I_UNSEEN, rays: r.data.addr, rt_first, ..*own });
            self.more.movable.extend(moves.then(|| movable(self.more.all.len(), row)));
            self.more.put(&x, row, mask, r.blas.addr, &o.see, whole);
        }
        if let Some(s) = sheet {
            self.own.lay(s, sizes[0]);
            self.more.lay(s, sizes[1]);
        }
    }
    pub fn tidy(&mut self) {
        self.used.sort_unstable();
        self.used.dedup();
        self.wants.sort_unstable_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.total_cmp(&a.2)));
        self.wants.dedup_by_key(|w| (w.0, w.1));
    }
    pub fn pour(&mut self, table: &mut Vec<InstanceGpu>, out: &mut Rays) {
        let base = table.len() as u32;
        let place = |r: InstanceGpu| InstanceGpu { rt_first: r.rt_first.wrapping_add(base), ..r };
        table.extend(self.rows.drain(..).map(place));
        out.add(&self.own, 0);
        out.add(&self.more, base);
        self.own.clear();
        self.more.clear();
    }
}
pub fn roofs(flags: u32) -> u8 {
    if flags & I_LEAKS == 0 { ROOFS } else { 0 }
}
pub fn mark(res: &mut Resources, used: &[(u32, u32)], wants: &[(u32, u32, f32)], n: u64) {
    for (m, p) in used {
        res.meshes[*m as usize].rays[*p as usize].used = n;
    }
    for (m, p, w) in wants {
        res.stream.want_ray(*m, *p, *w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    #[test]
    fn more_parts_know_how_far_behind_their_thing_they_are() {
        let see = See { flags: 0, rt: true, casts: true, way: 0.0, rough: 1.0, thin: false };
        let mut f = Found::default();
        f.own.put(&Mat4::IDENTITY, 2, 1, 7, &see, false);
        for k in 0..2u32 {
            f.rows.push(InstanceGpu { rt_first: k.wrapping_sub(2), ..InstanceGpu::zeroed() });
            f.more.put(&Mat4::IDENTITY, k, 1, 8, &see, false);
        }
        let (mut table, mut out) = (vec![InstanceGpu::zeroed(); 5], Rays::default());
        f.pour(&mut table, &mut out);
        let ids: Vec<u32> = out.all.iter().map(|r| r.id_mask & 0xff_ffff).collect();
        assert_eq!((ids, table.len()), (vec![2, 5, 6], 7));
        assert_eq!((table[5].rt_first, table[6].rt_first), (3, 4));
    }
    #[test]
    fn a_leaf_is_a_whole_card_only_where_the_card_is_small_in_the_picture() {
        let mut l = Look { meshes: &[], eye: Vec3::ZERO, rough: 1.0, whole: true };
        assert_eq!([10.0, 15.0].map(|way| l.is_whole(way, 0.02)), [false, true]);
        assert_eq!([15.0, 140.0, 160.0].map(|way| l.is_whole(way, 1.0)), [false, false, true]);
        l.whole = false;
        assert!(!l.is_whole(1e4, 0.02));
    }
    #[test]
    fn a_part_is_ordered_once_and_as_urgent_as_its_nearest_user() {
        let used = vec![(3, 1), (0, 2), (3, 1)];
        let mut f = Found { used, wants: vec![(1, 4, 0.1), (1, 4, 0.5), (0, 9, 0.2)], ..Default::default() };
        f.tidy();
        assert_eq!((f.used, f.wants), (vec![(0, 2), (3, 1)], vec![(0, 9, 0.2), (1, 4, 0.5)]));
    }
}
