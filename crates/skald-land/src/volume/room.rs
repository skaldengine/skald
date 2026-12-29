use super::{Volume, mouth::OUTER, soft_min};
use glam::{Vec2, Vec3, Vec3Swizzles};

const CLOSE: f32 = 0.5;

pub(super) struct Room<'a>(pub Vec<&'a Volume>);

impl<'a> Room<'a> {
    pub fn new(all: &'a [Volume], v: &'a Volume) -> Self {
        Self(if v.with.is_empty() { vec![v] } else { v.with.iter().map(|i| &all[*i]).collect() })
    }
    pub fn nearest(&self, p: Vec3) -> (usize, f32) {
        let near = |v: &Volume| p.cmpge(v.lo).all() && p.cmple(v.hi).all();
        let all = self.0.iter().enumerate().filter(|v| near(v.1)).map(|(i, v)| (i, v.tube(p)));
        all.fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a })
    }
    pub fn away(&self, p: Vec2) -> f32 {
        self.0.iter().map(|v| v.away(p)).fold(f32::MAX, f32::min)
    }
    pub fn solid(&self, p: Vec3, ground: f32) -> f32 {
        let (i, t) = self.nearest(p);
        let v = self.0[i];
        if v.hollow() { soft_min(ground, t, v.desc.soft * 0.5) } else { -soft_min(-ground, t, v.desc.soft) }
    }
}
impl Volume {
    pub(super) fn cell(&self) -> f32 {
        self.desc.cell.clamp(0.15, 4.0)
    }
    pub(super) fn spine(&self, step: f32) -> Vec<(Vec3, f32)> {
        let spot = |p: &[f32; 4]| (Vec3::new(p[0], p[1], p[2]), p[3]);
        let mut out = vec![spot(&self.points[0])];
        for w in self.points.windows(2) {
            let ((a, r), (b, s)) = (spot(&w[0]), spot(&w[1]));
            let n = if self.lone() { 1 } else { (a.distance(b) / step).ceil().max(1.0) as usize };
            out.extend((1..=n).map(|k| k as f32 / n as f32).map(|t| (a.lerp(b, t), r + (s - r) * t)));
        }
        out
    }
    fn touches(&self, o: &Volume) -> bool {
        if !self.hollow() || !o.hollow() || self.lo.cmpgt(o.hi).any() || self.hi.cmplt(o.lo).any() {
            return false;
        }
        let wide = self.desc.tall.max(1.0) * (1.0 + self.desc.rough * 0.7);
        let more = CLOSE + o.desc.rough * o.points[0][3] * 0.7;
        let least = self.points.iter().map(|p| p[3]).fold(f32::MAX, f32::min).max(0.2);
        let meets = |(p, r): &(Vec3, f32)| o.tube(*p) * o.desc.tall.clamp(0.2, 1.0) < r * wide + more;
        self.spine(least * 0.5).iter().any(meets) || self.mouth.around().any(|p| o.mouth.away(p) < OUTER)
    }
}
pub fn gather(all: &mut [Volume]) {
    let mut group: Vec<usize> = (0..all.len()).collect();
    for b in 0..all.len() {
        for a in 0..b {
            let (from, to) = (group[b].max(group[a]), group[b].min(group[a]));
            if from != to && all[a].touches(&all[b]) {
                group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
            }
        }
    }
    for (i, v) in all.iter_mut().enumerate() {
        v.with = (0..group.len()).filter(|k| group[*k] == group[i]).collect();
    }
}
