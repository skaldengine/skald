use super::{EDGE, Job, MOST, Portraits, Sheet, WHOLE, bake::PARTS};
use crate::{
    View,
    fields::Field,
    frame::{eye::Eye, mark},
    res::{GpuMesh, Resources, rays::choose},
};
use anyhow::Result;
use glam::{Mat4, Vec3};

const LEAST: f32 = 1.5;
const TURN: u64 = 16;
pub(super) const PORTION: u32 = 4;
const PATIENCE: u64 = 240;
const LINGER: u64 = 600;
const SOON: f32 = 0.7;

fn suits(res: &Resources, m: &GpuMesh, light: bool) -> bool {
    m.model.is_some()
        && (light || !m.rays.is_empty())
        && m.gpu.sphere[3] >= LEAST
        && m.skin == 0
        && m.clear.kinds == 0
        && !res.owned(m.material_names.iter()).any
}
fn turning(eye: &Eye, radius: f32, px: f32) -> f32 {
    2.0 * radius * eye.lod_px * eye.lod / px
}
fn is_beyond(f: &Field, eye: Vec3, from: f32) -> bool {
    f.blocks.iter().any(|b| eye.distance(Vec3::from_slice(b)) + b[3] > from)
}

impl Portraits {
    fn search(&self, res: &Resources, v: &View, eye: &Eye) -> Vec<(u32, u64)> {
        let mut all: Vec<u32> = vec![];
        let from = |i: u32| SOON * turning(eye, res.meshes[i as usize].gpu.sphere[3], self.budget.px());
        let fit = |name: &String| {
            let i = *res.mesh_ids.get(name)?;
            suits(res, &res.meshes[i as usize], self.light).then_some(i)
        };
        for f in v.fields.iter().filter(|f| f.looks.wind) {
            let far = |i: &u32| {
                let from = from(*i);
                self.light && f.looks.rt || (f.looks.far <= 0.0 || f.looks.far > from) && is_beyond(f, eye.pos, from)
            };
            all.extend(f.looks.models.iter().filter_map(fit).filter(far));
        }
        if let Some(g) = &v.growth {
            let tall = g.sorts.iter().filter(|s| s.wind && !s.grass);
            all.extend(
                tall.filter_map(|s| fit(&s.model).filter(|i| self.light && s.rt || s.far * g.limit[1] > from(*i))),
            );
        }
        all.sort_unstable();
        all.dedup();
        let size = |i: &u32| res.meshes[*i as usize].gpu.sphere[3];
        all.sort_by(|a, b| size(b).total_cmp(&size(a)));
        all.truncate(MOST);
        all.into_iter().map(|i| (i, res.meshes[i as usize].key)).collect()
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
            if self.sheets.len() >= MOST {
                let asked = |s: &Sheet| self.asked.contains(&(s.mesh, s.key));
                let Some(old) = self.sheets.iter().position(|s| !asked(s)) else { break };
                self.sheets.remove(old);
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
    fn a_picture_is_as_fine_as_the_mesh_behind_it() {
        let d = distance(5.0);
        assert!((0.0025 + 0.0007 * d - 0.0625).abs() < 1e-5, "{d}");
        assert_eq!(distance(0.1), 0.0);
    }
}
