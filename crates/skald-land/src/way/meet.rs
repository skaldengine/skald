use super::Way;
use glam::Vec3Swizzles;

const STEEPER: f32 = 0.03;
const LEAST: f32 = 20.0;
const APART: f32 = 12.0;

impl Way {
    pub(crate) fn meets(&self, other: &Self) -> Vec<(f32, f32)> {
        let last = self.points.len() - 1;
        let (mut out, mut was): (Vec<(f32, f32)>, Option<f32>) = (vec![], None);
        for (i, p) in self.points.iter().enumerate() {
            let near = other.within(p.pos.xz(), other.widest() * 0.5 + self.step);
            if let Some(n) = near {
                let (s, there) = (i as f32 * self.step, other.at(n.s));
                let ends = !self.closed && (i == 0 || i == last) && n.away <= there.width * 0.5;
                if (ends || was.is_some_and(|w| w * n.side <= 0.0)) && !self.is_marked(&out, s) {
                    out.push((s, there.pos.y));
                }
            }
            was = near.map(|n| n.side);
        }
        out
    }
    pub(crate) fn is_marked(&self, marks: &[(f32, f32)], s: f32) -> bool {
        marks.iter().any(|m| self.ahead(m.0, s).abs() <= APART)
    }
    pub(crate) fn pull(&mut self, marks: &[(f32, f32)]) {
        let one = |&(s, y): &(f32, f32)| {
            let off = y - self.at(s).pos.y;
            let others = marks.iter().map(|m| self.ahead(s, m.0).abs()).filter(|d| *d > APART);
            (s, off, others.fold((off.abs() * 1.5 / STEEPER).max(LEAST), f32::min))
        };
        let all: Vec<(f32, f32, f32)> = marks.iter().map(one).collect();
        for i in 0..self.points.len() {
            let s = i as f32 * self.step;
            let more: f32 = all
                .iter()
                .map(|(at, off, reach)| {
                    let t = (self.ahead(*at, s).abs() / reach).min(1.0);
                    off * (1.0 - t * t * (3.0 - 2.0 * t))
                })
                .sum();
            self.points[i].pos.y += more;
        }
    }
}
