use super::{stock::Stock, supply::Job};
use skald_render::{Renderer, TexSet};
use std::time::Duration;

const ROOMY: f32 = 0.6;
const KEEP: Duration = Duration::from_secs(6);
pub(super) const SLIM: u32 = 1024;
const SLIMMED: f64 = 0.75;
const LOOSE: f64 = 0.92;

fn modest(refused: u64) -> f32 {
    0.92f32.powi(refused.min(6) as i32)
}

fn scarce(r: &Renderer) -> bool {
    let (used, total) = r.gpu.memory();
    used as f32 >= total as f32 * ROOMY
}

fn cost(s: &TexSet, px: u32, slim: bool) -> f64 {
    let px = px.min(s.full);
    let fat = s.bytes as f64 / if s.slim { SLIMMED } else { 1.0 };
    fat * (px as f64 / s.px.max(1) as f64).powi(2) * if slim && px >= SLIM { SLIMMED } else { 1.0 }
}

impl Stock {
    pub(super) fn saving(&self, r: &Renderer) -> (bool, f32) {
        let (used, total) = r.gpu.memory();
        let have: u64 = r.res.sets.values().map(|s| s.bytes).sum();
        let share = self.share * modest(self.refused);
        let room = (total as f64 * share as f64 - used.saturating_sub(have) as f64).max(256e6);
        let sum = |k: f32, slim: bool| r.res.sets.iter().map(|(n, s)| cost(s, self.wish(n, k), slim)).sum::<f64>();
        let ease = if self.slim { LOOSE } else { 1.0 };
        if sum(1.0, false) <= room * ease {
            return (false, 1.0);
        }
        let mut k = 1.0f32;
        while k > 0.05 && sum(k, true) > room {
            k *= 0.8;
        }
        (true, k)
    }
    pub(super) fn coarser(&self, r: &Renderer) -> Vec<Job> {
        let tight = self.thrift < 1.0;
        let all = r.res.sets.iter().filter_map(|(n, s)| Some((n, s, self.want.get(n)?)));
        all.filter(|(n, s, w)| {
            let px = self.goal(n);
            let fat = self.slim && !s.slim && s.px >= SLIM && s.px >= px;
            fat || s.px > px * if tight { 1 } else { 2 } && (tight || w.since.elapsed() > KEEP)
        })
        .map(|(n, _, _)| Job::Set(n.clone(), self.goal(n)))
        .collect()
    }
    pub(super) fn make_room(&mut self, r: &mut Renderer) {
        if scarce(r) {
            while self.drop_one(r) {}
        }
    }
    pub(super) fn tidy(&mut self, r: &mut Renderer) {
        if !scarce(r) {
            return;
        }
        let have = [r.res.sets.len(), r.res.mesh_ids.len()];
        if self.clean == Some(have) {
            return;
        }
        if !self.drop_one(r) {
            self.clean = Some(have);
        }
    }
    fn drop_one(&self, r: &mut Renderer) -> bool {
        let set = |n: &&String| !self.need.sets.contains(*n) && !self.next.sets.contains(*n);
        let model = |n: &&String| !self.need.models.contains(*n) && !self.next.models.contains(*n);
        if let Some(n) = r.res.sets.keys().find(set).cloned() {
            r.res.drop_set(&n);
        } else if let Some(n) = r.res.mesh_ids.keys().find(model).cloned() {
            r.res.drop_mesh(&n);
        } else {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slim_set_is_counted_like_the_whole_one() {
        let fat = TexSet { px: 2048, full: 4096, bytes: 48, ..Default::default() };
        let slim = TexSet { bytes: 36, slim: true, ..fat };
        for s in [fat, slim] {
            let all = [(4096, false), (8192, true), (2048, true), (512, true)].map(|(px, thin)| cost(&s, px, thin));
            assert_eq!(all, [192.0, 144.0, 36.0, 3.0]);
        }
    }
    #[test]
    fn every_refusal_leaves_a_little_less_to_the_textures() {
        assert_eq!(modest(0), 1.0);
        assert!(modest(1) < 1.0 && modest(3) < modest(1) && modest(1000) > 0.6);
    }
}
