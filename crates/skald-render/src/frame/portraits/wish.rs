use super::{EDGE, Job, Portraits, SIDE, Sheet, WHOLE, bake::PARTS};
use crate::{
    View,
    fields::Field,
    frame::{eye::Eye, mark},
    res::{GpuMesh, Resources, rays::choose},
};
use anyhow::Result;
use glam::{Mat4, Vec3};
use std::collections::BTreeMap;

const KINDS: [u64; 2] = [16, 48];
const SHARE: u64 = 24;
const KEPT: f32 = 1.5;
const LEAST: f32 = 1.5;
const TURN: u64 = 16;
pub(super) const PORTION: u32 = 4;
const PATIENCE: u64 = 240;
const LINGER: u64 = 600;
const SOON: f32 = 0.7;

pub(super) fn suits(m: &GpuMesh, light: bool) -> bool {
    m.model.is_some() && (light || !m.rays.is_empty()) && m.gpu.sphere[3] >= LEAST && m.skin == 0 && m.clear.kinds == 0
}
pub(super) fn turns(res: &Resources, m: &GpuMesh, light: bool) -> bool {
    suits(m, light) && !res.owned(m.material_names.iter()).any
}
fn turning(eye: &Eye, radius: f32, px: f32) -> f32 {
    2.0 * radius * eye.lod_px * eye.lod / px
}
fn is_beyond(f: &Field, eye: Vec3, from: f32) -> bool {
    f.blocks.iter().any(|b| eye.distance(Vec3::from_slice(b)) + b[3] > from)
}

fn size(light: bool) -> u64 {
    let edge = (SIDE * EDGE) as u64;
    edge * edge * if light { 16 } else { 12 } * 4 / 3
}
fn most(vram: u64, light: bool) -> usize {
    (vram / SHARE / size(light)).clamp(KINDS[0], KINDS[1]) as usize
}
fn dearest(all: BTreeMap<u32, f32>, most: usize) -> Vec<u32> {
    let mut all: Vec<(u32, f32)> = all.into_iter().collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.into_iter().take(most).map(|a| a.0).collect()
}

impl Portraits {
    fn search(&self, res: &Resources, v: &View, eye: &Eye) -> Vec<(u32, u64)> {
        let all = self.around(res, v, (eye, self.light), &|m| turns(res, m, self.light));
        let all = dearest(all, most(res.gpu.limits.vram, self.light));
        all.into_iter().map(|i| (i, res.meshes[i as usize].key)).collect()
    }
    pub(super) fn around(
        &self,
        res: &Resources,
        v: &View,
        (eye, light): (&Eye, bool),
        fits: &dyn Fn(&GpuMesh) -> bool,
    ) -> BTreeMap<u32, f32> {
        let mut all: BTreeMap<u32, f32> = BTreeMap::new();
        let from = |i: u32| SOON * turning(eye, res.meshes[i as usize].gpu.sphere[3], self.budget.px());
        let fit = |name: &String| {
            let i = *res.mesh_ids.get(name)?;
            fits(&res.meshes[i as usize]).then_some(i)
        };
        for f in v.fields.iter().filter(|f| f.looks.wind) {
            let far = |i: &u32| {
                let from = from(*i);
                light && f.looks.rt || (f.looks.far <= 0.0 || f.looks.far > from) && is_beyond(f, eye.pos, from)
            };
            let each = f.seeds.len() as f32 / f.looks.models.len().max(1) as f32;
            f.looks.models.iter().filter_map(fit).filter(far).for_each(|i| *all.entry(i).or_default() += each);
        }
        if let Some(g) = &v.growth {
            let there = g.soil().standing(g.sorts.len());
            for (s, n) in g.sorts.iter().zip(there).filter(|(s, n)| *n > 0 && s.wind && !s.grass) {
                if let Some(i) = fit(&s.model).filter(|i| light && s.rt || s.far * g.limit[1] > from(*i)) {
                    *all.entry(i).or_default() += n as f32;
                }
            }
        }
        for (i, n) in &mut all {
            let (m, kept) = (&res.meshes[*i as usize], self.sheets.iter().any(|s| s.mesh == *i));
            *n *= m.gpu.sphere[3].powi(2) * if kept { KEPT } else { 1.0 };
        }
        all
    }
    pub fn wish(&mut self, res: &mut Resources, v: &View, eye: &Eye, now: u64, exact: bool) -> Result<()> {
        self.jobs.clear();
        if exact {
            self.budget.rest();
        }
        if exact || now.is_multiple_of(TURN) || self.moves != res.moves() {
            self.moves = res.moves();
            self.asked = self.search(res, v, eye);
        }
        self.keep(res, now)?;
        let mut left = if exact { u32::MAX } else { PORTION };
        for k in 0..self.sheets.len() {
            if left == 0 || self.sheets[k].used != now || !self.sheets[k].is_due(res, now, (exact, self.light)) {
                continue;
            }
            let first = self.sheets[k].done;
            let count = left.min(WHOLE - first);
            left -= count;
            self.jobs.push(Job { sheet: k, first, count });
        }
        Ok(())
    }
    fn keep(&mut self, res: &Resources, now: u64) -> Result<()> {
        let there = |s: &Sheet| res.meshes.get(s.mesh as usize).is_some_and(|m| m.key == s.key);
        self.sheets.retain(|s| there(s) && s.used + LINGER > now);
        for (mesh, key) in &self.asked {
            if let Some(s) = self.sheets.iter_mut().find(|s| (s.mesh, s.key) == (*mesh, *key)) {
                s.used = now;
                continue;
            }
            if res.meshes.get(*mesh as usize).is_none_or(|m| m.key != *key) {
                continue;
            }
            if self.sheets.len() >= most(res.gpu.limits.vram, self.light) {
                let asked = |s: &Sheet| self.asked.contains(&(s.mesh, s.key));
                let Some(old) = self.sheets.iter().position(|s| !asked(s)) else { break };
                self.sheets.remove(old);
            }
            if self.sheets.len() >= KINDS[0] as usize && !res.gpu.has_room(size(self.light)) {
                continue;
            }
            self.sheets.push(Sheet::new(&res.gpu, res, *mesh, now, self.light)?);
        }
        Ok(())
    }
}
impl Sheet {
    fn is_due(&mut self, res: &mut Resources, now: u64, (exact, light): (bool, bool)) -> bool {
        if self.looks != res.looks() {
            (self.looks, self.settled, self.done, self.since) = (res.looks(), false, 0, now);
            self.turns = 0;
            self.parts.clear();
            self.gpu.material = res.leaves(&res.meshes[self.mesh as usize]);
        }
        if light {
            return self.is_due_drawn(res.stream.arrived(), now, exact);
        }
        if self.settled {
            return false;
        }
        if self.done > 0 && self.done < WHOLE {
            mark(res, &self.parts, &[], now);
            return true;
        }
        if self.done > 0 && !exact {
            self.settled = true;
            return false;
        }
        let (parts, wants) = parts(res, self.mesh);
        mark(res, &parts, &wants, now);
        let whole = wants.is_empty();
        if parts.is_empty() || !whole && !exact && now < self.since + PATIENCE {
            return false;
        }
        self.settled = whole && exact;
        if self.done > 0 && parts == self.parts {
            return false;
        }
        (self.parts, self.done) = (parts, 0);
        true
    }
}
type Parts = (Vec<(u32, u32)>, Vec<(u32, u32, f32)>);
fn parts(res: &Resources, mesh: u32) -> Parts {
    let m = &res.meshes[mesh as usize];
    let (mut used, mut wants) = (vec![], vec![]);
    let cam = Vec3::new(m.center.x, m.max.y + distance(m.gpu.sphere[3]), m.center.z);
    choose(m, &Mat4::IDENTITY, 1.0, cam, 1.0, &mut |p| used.push((mesh, p)), &mut |p, w| wants.push((mesh, p, w)));
    used.truncate(PARTS);
    (used, wants)
}
fn distance(radius: f32) -> f32 {
    ((radius / EDGE as f32 - 0.0025) / 0.0007).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wood_of_many_kinds_has_a_picture_of_each() {
        assert_eq!([2, 6, 8, 24].map(|gb| most(gb << 30, false)), [16, 40, 48, 48]);
        assert_eq!([2, 8, 24].map(|gb| most(gb << 30, true)), [16, 40, 48]);
        let all: BTreeMap<u32, f32> = (0..40).map(|i| (i, if i == 7 { 900.0 } else { i as f32 })).collect();
        assert_eq!(dearest(all.clone(), 48).len(), 40);
        assert_eq!(dearest(all, 3), [7, 39, 38]);
    }
    #[test]
    fn a_picture_is_as_fine_as_the_mesh_behind_it() {
        let d = distance(5.0);
        assert!((0.0025 + 0.0007 * d - 0.0625).abs() < 1e-5, "{d}");
        assert_eq!(distance(0.1), 0.0);
    }
}
