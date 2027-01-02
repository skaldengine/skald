use super::{BonePose, bits};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

const FINE: f32 = 0.02;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Slides {
    bones: Vec<u32>,
    span: f32,
}
impl Slides {
    pub fn of(poses: &[BonePose]) -> Self {
        let bones = poses.iter().map(|p| p.slide.len()).max().unwrap_or(0);
        let seen = |i: &usize| poses.iter().filter_map(|p| p.slide.get(*i)).any(|s| *s != Vec3::ZERO);
        let bones = (0..bones).filter(seen).map(|i| i as u32).collect();
        let span = poses.iter().flat_map(|p| &p.slide).map(|s| s.abs().max_element()).fold(0.0, f32::max);
        Self { bones, span }
    }
    pub fn is_empty(&self) -> bool {
        self.bones.is_empty()
    }
    pub fn check(&self, bones: usize) -> Result<()> {
        let good = self.bones.iter().all(|b| (*b as usize) < bones) && self.span.is_finite();
        ensure!(good, "the file is damaged");
        Ok(())
    }
    pub fn pack(&self, poses: &[BonePose], most: f32, out: &mut Vec<u8>) {
        for b in &self.bones {
            let v = poses.iter().map(|p| p.slide.get(*b as usize).copied().unwrap_or_default()).collect();
            out.extend(bits::pack_slide(v, self.span, most.min(self.span * FINE)));
        }
    }
    #[inline]
    pub fn unpack(&self, mut b: &[u8], i: usize, n: usize, u: f32, bones: usize, out: &mut Vec<Vec3>) {
        out.clear();
        if self.bones.is_empty() {
            return;
        }
        out.resize(bones, Vec3::ZERO);
        for k in &self.bones {
            let (at, len) = bits::unpack_slide(b, i, n, u, self.span);
            out[*k as usize] = at;
            b = &b[len..];
        }
    }
}
