use super::{Spot, Way, find::PACK};
use glam::{Vec2, Vec3Swizzles};

const STEEPER: f32 = 0.03;
const LEAST: f32 = 20.0;
const APART: f32 = 12.0;
const LEAN: f32 = 30.0;
const NEAR: f32 = 0.1;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Meet {
    pub s: f32,
    pub y: f32,
    pub there: Spot,
}
struct Pull {
    s: f32,
    off: f32,
    reach: f32,
}
impl Pull {
    fn at(&self, w: &Way, s: f32) -> f32 {
        let t = (w.ahead(self.s, s).abs() / self.reach).min(1.0);
        self.off * (1.0 - t * t * (3.0 - 2.0 * t))
    }
}

impl Way {
    pub(crate) fn meets(&self, other: &Self) -> Vec<Meet> {
        let last = self.points.len() - 1;
        let (mut out, mut was): (Vec<Meet>, Option<f32>) = (vec![], None);
        let reach = other.widest() * 0.5 + self.step;
        let close: Vec<bool> = self.blocks.iter().map(|b| other.comes_near(b.mid, b.r + reach + NEAR)).collect();
        for (i, p) in self.points.iter().enumerate() {
            if !close[(i / PACK).min(close.len() - 1)] {
                was = None;
                continue;
            }
            let near = other.within(p.pos.xz(), reach);
            if let Some(n) = near {
                let (s, there) = (i as f32 * self.step, other.at(n.s));
                let ends = !self.closed && (i == 0 || i == last) && n.away <= there.width * 0.5;
                if (ends || was.is_some_and(|w| w * n.side <= 0.0)) && !self.is_marked(&out, s) {
                    out.push(Meet { s, y: there.pos.y, there });
                }
            }
            was = near.map(|n| n.side);
        }
        out
    }
    pub(crate) fn is_marked(&self, marks: &[Meet], s: f32) -> bool {
        marks.iter().any(|m| self.ahead(m.s, s).abs() <= APART)
    }
    pub(crate) fn pull(&mut self, marks: &[Meet]) {
        let free = |w: &Self, s: f32, reach: f32| {
            marks.iter().map(|m| w.ahead(s, m.s).abs()).filter(|d| *d > APART).fold(reach, f32::min)
        };
        let rise = |m: &Meet| {
            let off = m.y - self.at(m.s).pos.y;
            Pull { s: m.s, off, reach: free(self, m.s, (off.abs() * 1.5 / STEEPER).max(LEAST)) }
        };
        let all: Vec<Pull> = marks.iter().map(rise).collect();
        self.add(&all, |p, v| p.pos.y += v);
        let lean = |m: &Meet| {
            let own = self.at(m.s);
            Pull { s: m.s, off: tilt(&own, &m.there) - own.bank, reach: free(self, m.s, LEAN) }
        };
        let all: Vec<Pull> = marks.iter().map(lean).collect();
        self.add(&all, |p, v| p.bank += v);
    }
    fn add(&mut self, all: &[Pull], set: impl Fn(&mut super::Point, f32)) {
        for i in 0..self.points.len() {
            let s = i as f32 * self.step;
            let more: f32 = all.iter().map(|p| p.at(self, s)).sum();
            set(&mut self.points[i], more);
        }
    }
}
fn tilt(own: &Spot, there: &Spot) -> f32 {
    let flat = |s: &Spot| s.dir.xz().normalize_or(Vec2::NEG_Y);
    let (a, b) = (flat(own), flat(there));
    let across = b.dot(Vec2::new(-a.y, a.x));
    if across.abs() < 0.4 {
        return own.bank;
    }
    -((there.grade - a.dot(b) * own.grade) / across).atan().to_degrees()
}
