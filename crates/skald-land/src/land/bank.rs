use crate::{line::Line, noise::smooth, way::Near};
use glam::Vec2;

pub(crate) const SPREAD: f32 = 2.5;
const CUT: f32 = 1.1;
const FILL: f32 = 0.7;
const STEEPER: f32 = 0.05;
const TURN: f32 = 8.0;
const REST: f32 = 3.0;
const BELOW: f32 = 0.03;
const EDGE: f32 = 0.5;

pub(super) struct Bed {
    pub y: f32,
    pub sink: f32,
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Hold {
    pub y: f32,
    pub near: f32,
    pub on: f32,
}

impl Line {
    pub(super) fn shape(&self, p: Vec2, h: f32, least: f32, hold: impl FnOnce() -> Hold) -> Bed {
        let Some(n) = self.way.within(p, self.reach()) else { return Bed { y: h, sink: 0.0 } };
        let hold = hold();
        let bed = |n: &Near| self.bed(n, h, least, &hold);
        let own = bed(&n);
        if !self.folds {
            return own;
        }
        let Some(m) = self.way.again(p, n.s, TURN, self.reach()) else { return own };
        let mine = smooth(0.0, 0.5, (m.away - n.away) / (m.away + n.away + 0.01));
        let other = smooth(TURN, TURN * 2.0, self.way.ahead(n.s, m.s).abs());
        let there = bed(&m);
        Bed { y: own.y + (there.y - own.y) * 0.5 * (1.0 - mine) * other, sink: own.sink.max(there.sink) }
    }
    pub(super) fn holds(&self, p: Vec2) -> Option<Hold> {
        let edge = self.desc.shoulder() + REST;
        let n = self.way.within(p, self.widest * 0.5 + edge)?;
        let (s, there) = (self.way.at(n.s), self.grounded(n.s));
        let half = s.width * 0.5;
        Some(Hold {
            y: s.pos.y - self.desc.lift + lean(&s, self.desc.crown(), n.side.clamp(-half, half)),
            near: (1.0 - smooth(0.0, edge, n.away - half)) * there,
            on: (1.0 - smooth(0.0, EDGE, n.away - half)) * there,
        })
    }
    pub(crate) fn under(&self, p: Vec2) -> f32 {
        let Some(n) = self.way.within(p, self.widest * 0.5).filter(|_| !self.desc.surface.is_empty()) else {
            return 0.0;
        };
        BELOW * smooth(0.0, 0.3, self.way.at(n.s).width * 0.5 - n.away)
    }
    pub(super) fn dent(&self, p: Vec2, least: f32) -> f32 {
        let Some(n) = self.way.within(p, self.widest * 0.5) else { return 0.0 };
        dug(least, self.way.at(n.s).width * 0.5, n.away)
    }
    fn grounded(&self, s: f32) -> f32 {
        self.bridges.iter().map(|b| smooth(0.0, 2.5, (b[0] - s).max(s - b[1]))).product()
    }
    pub(super) fn turns_back(&self) -> bool {
        let count = (self.way.length() / 4.0) as usize;
        (0..count).any(|k| {
            let s = k as f32 * 4.0;
            let p = self.way.at(s).pos;
            self.way.again(Vec2::new(p.x, p.z), s, TURN, self.reach() * 2.0).is_some()
        })
    }
    fn bed(&self, n: &Near, h: f32, least: f32, hold: &Hold) -> Bed {
        let (s, d) = (self.way.at(n.s), &self.desc);
        let half = s.width * 0.5;
        let y = s.pos.y - d.lift + lean(&s, d.crown(), n.side.clamp(-half, half));
        let y = y + (hold.y - y) * hold.near;
        let y = y - (n.away - half).min(d.shoulder()).max(0.0) * 0.04;
        let over = (n.away - half - d.shoulder()).max(0.0);
        let k = d.shape().min(1.0) * self.grounded(n.s);
        Bed {
            y: h + (slope(h, y, over, d.blend) - h) * k,
            sink: if d.surface.is_empty() { 0.0 } else { dug(least, half, n.away) * k },
        }
    }
}
fn dug(least: f32, half: f32, away: f32) -> f32 {
    (0.07 + least * 0.1).min(1.5) * (1.0 - smooth(half - 0.35, half - 0.05, away))
}
fn slope(h: f32, y: f32, over: f32, blend: f32) -> f32 {
    let blend = blend.max(0.05);
    let soft = y + (h - y) * smooth(0.0, 1.0, over / blend);
    let round = (over * 0.35).clamp(1e-4, 0.9);
    let more = over * over * STEEPER;
    let cut = least_of(h, y + over * CUT + more, round);
    let bank = -least_of(-cut, over * FILL + more - y, round);
    let new = soft + (bank - soft) * smooth(blend / 12.0, blend / 3.0, (h - y).abs());
    let end = blend * SPREAD;
    h + (new - h) * (1.0 - smooth(end * 0.6, end, over))
}
fn least_of(a: f32, b: f32, r: f32) -> f32 {
    let k = (r - (a - b).abs()).max(0.0) / r;
    a.min(b) - k * k * r * 0.25
}
pub fn lean(s: &crate::way::Spot, crown: f32, side: f32) -> f32 {
    let crown = crown * (1.0 - (s.bank.abs() / 3.0).min(1.0));
    -side * s.bank.to_radians().tan() - side.abs() * crown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        desc::{SplineDesc, SplineKind},
        way::Way,
    };

    fn road(rows: &str, ground: impl Fn(f32, f32) -> f32) -> Line {
        let d = SplineDesc { name: "r".into(), kind: SplineKind::Road, rows: rows.into(), ..Default::default() };
        let mut l = Line::new("r", d.kind, Way::new(&d, ground).unwrap(), d);
        l.folds = l.turns_back();
        l
    }
    #[test]
    fn a_road_in_a_steep_slope_takes_only_what_it_needs() {
        let hill = |x: f32, _: f32| x * 0.84;
        let l = road("0 0\n0 -200", hill);
        assert!(!l.folds);
        let at = |x: f32| l.shape(Vec2::new(x, -100.0), hill(x, 0.0), 0.25, Hold::default).y;
        assert!(at(0.0).abs() < 0.05 && at(2.5).abs() < 0.15 && at(-2.5).abs() < 0.15);
        for x in [16.0, 24.0, 33.0, -16.0, -24.0, -33.0] {
            assert!((at(x) - hill(x, 0.0)).abs() < 0.2, "{x}: {} instead of {}", at(x), hill(x, 0.0));
        }
        let steepest = (-400..400).map(|k| (at(k as f32 * 0.1 + 0.1) - at(k as f32 * 0.1)).abs()).fold(0.0, f32::max);
        assert!(steepest < 0.2, "{steepest}");
    }
    #[test]
    fn a_low_bank_runs_out_softly() {
        for h in [0.4, -0.4] {
            assert!((slope(h, 0.0, 6.0, 12.0) - h * 0.5).abs() < 1e-3);
            assert!((slope(h, 0.0, 12.0, 12.0) - h).abs() < 1e-3 && slope(h, 0.0, 0.0, 12.0).abs() < 1e-3);
        }
    }
    #[test]
    fn there_is_no_step_between_the_arms_of_a_bend() {
        let hill = |x: f32, _: f32| x * 0.4;
        let l = road("0 0\n0 -60\n4 -84\n12 -92\n20 -84\n24 -60\n24 0", hill);
        assert!(l.folds);
        for z in [-20.0, -50.0, -70.0, -80.0] {
            let at = |k: i32| {
                let x = k as f32 * 0.1;
                l.shape(Vec2::new(x, z), hill(x, z), 0.25, Hold::default).y
            };
            let step = (-100..340).map(|k| (at(k + 1) - at(k)).abs()).fold(0.0, f32::max);
            assert!(step < 0.5, "{z}: {step}");
        }
    }
}
