use super::{Mask, SoleState};
use glam::Vec3;
use skald_asset::motion::{BonePose, Human as H, Skeleton, Spot, Take};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct BoneClip {
    pub take: Arc<Take>,
    pub skel: Arc<Skeleton>,
    pub from: f32,
    pub to: f32,
    pub mask: Mask,
    pub base: Option<Arc<BonePose>>,
    pub mirror: Option<Arc<Vec<usize>>>,
    pub two: f32,
    pub plant: bool,
    pub turn: bool,
}
impl BoneClip {
    pub fn new(take: Arc<Take>, skel: Arc<Skeleton>) -> Self {
        Self {
            from: 0.0,
            to: take.len(),
            take,
            skel,
            mask: Mask::full(),
            base: None,
            mirror: None,
            two: 0.0,
            plant: true,
            turn: true,
        }
    }
    pub fn len(&self) -> f32 {
        self.to - self.from
    }
    pub fn sample(&self, t: f32, out: &mut BonePose) {
        self.take.sample(self.from + t, out);
        if let Some(m) = &self.mirror {
            *out = out.mirrored(m);
        }
        if let Some(b) = &self.base {
            *out = out.minus(b);
        }
    }
    pub fn travel(&self, a: f32, b: f32) -> Spot {
        let s = self.take.travel(self.from + a, self.from + b);
        if self.mirror.is_some() { flip(s) } else { s }
    }
    pub fn soles(&self, t: f32) -> [SoleState; 2] {
        let s = soles(&self.take, &self.skel, self.from + t);
        if self.mirror.is_some() { [s[1], s[0]].map(|s| SoleState { land: s.land * SIDE, ..s }) } else { s }
    }
}
const SIDE: Vec3 = Vec3::new(-1.0, 1.0, 1.0);

pub fn flip(s: Spot) -> Spot {
    Spot { pos: s.pos * SIDE, yaw: -s.yaw }
}
pub fn soles(take: &Take, s: &Skeleton, t: f32) -> [SoleState; 2] {
    [0, 1].map(|k| {
        let Some((past, left)) = take.swing(t, k) else { return SoleState { down: true, ..Default::default() } };
        let mut p = BonePose::default();
        take.sample(t + left, &mut p);
        let way = take.travel(t, t + left);
        SoleState {
            down: false,
            air: past / (past + left),
            left,
            land: way.pos + way.turn() * ball(s, &p, k).with_y(0.0),
        }
    })
}
pub fn ball(s: &Skeleton, p: &BonePose, k: usize) -> Vec3 {
    let (mut q, mut at) = (p.rot[H::HIPS], p.root);
    for i in [H::LEG[k], H::SHIN[k], H::FOOT[k], H::TOE[k]] {
        at += q * s.offset[i];
        q = (q * p.rot[i]).normalize();
    }
    at
}
