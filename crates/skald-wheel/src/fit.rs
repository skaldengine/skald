use crate::{Raw, Role};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SLACK: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fit {
    pub axis: usize,
    pub rest: f32,
    pub full: f32,
}
impl Fit {
    pub fn value(&self, r: &Raw) -> f32 {
        let (Some(v), way) = (r.axes.get(self.axis), self.full - self.rest) else { return 0.0 };
        if way.abs() < 0.02 {
            return 0.0;
        }
        (((v - self.rest) / way - SLACK) / (1.0 - 2.0 * SLACK)).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub axis: usize,
    pub left: f32,
    pub centre: f32,
    pub right: f32,
}
impl Turn {
    pub fn plain(axis: usize) -> Self {
        Self { axis, left: 0.0, centre: 0.5, right: 1.0 }
    }
    pub fn value(&self, r: &Raw) -> f32 {
        let Some(v) = r.axes.get(self.axis) else { return 0.0 };
        let (right, left) = (self.right - self.centre, self.left - self.centre);
        let off = v - self.centre;
        let way = if off * right >= 0.0 { right } else { -left };
        if way.abs() < 0.02 { 0.0 } else { (off / way).clamp(-1.0, 1.0) }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steer: Option<Turn>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fits: BTreeMap<Role, Fit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip: Option<bool>,
}

impl Profile {
    pub fn mend(&mut self) {
        self.steer = self.steer.filter(|t| [t.left, t.centre, t.right].iter().all(|v| v.is_finite()));
        self.fits.retain(|_, f| f.rest.is_finite() && f.full.is_finite());
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub range: f32,
    pub lock: f32,
    pub dead: f32,
    pub curve: f32,
    pub invert: bool,
    pub strength: f32,
    pub flip: Option<bool>,
}
impl Default for Tune {
    fn default() -> Self {
        Self { range: 900.0, lock: 540.0, dead: 0.0, curve: 0.0, invert: false, strength: 0.4, flip: None }
    }
}
impl Tune {
    pub fn steer(&self, turn: f32) -> f32 {
        let v = (turn * self.range.max(1.0) / self.lock.min(self.range).max(1.0)).clamp(-1.0, 1.0);
        let far = (v.abs() - self.dead).max(0.0) / (1.0 - self.dead).max(0.01);
        let v = far.min(1.0).powf(1.0 + self.curve.max(0.0)).copysign(v);
        if self.invert { -v } else { v }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Rest {
    begun: bool,
    moved: bool,
    side: Option<f32>,
    last: f32,
}
impl Rest {
    pub fn see(&mut self, v: f32) {
        let begun = std::mem::replace(&mut self.begun, true);
        let asleep = self.last == 0.0 || self.last == 0.5;
        if begun && !self.moved && asleep && v > 0.85 {
            self.side = Some(1.0);
        }
        self.moved |= begun && v != self.last;
        self.last = v;
        if self.side.is_none() && !(0.15..=0.85).contains(&v) {
            self.side = Some(v.round());
        }
    }
    pub fn fit(&self, axis: usize) -> Option<Fit> {
        self.side.map(|rest| Fit { axis, rest, full: 1.0 - rest })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(axis: usize, v: f32) -> Raw {
        let mut r = Raw::default();
        r.axes[axis] = v;
        r
    }
    #[test]
    fn a_pedal_may_count_backwards() {
        let f = Fit { axis: 1, rest: 1.0, full: 0.0 };
        assert_eq!((f.value(&at(1, 1.0)), f.value(&at(1, 0.98)), f.value(&at(1, 0.0))), (0.0, 0.0, 1.0));
        assert!((f.value(&at(1, 0.5)) - 0.5).abs() < 1e-4);
        assert_eq!(Fit { axis: 99, rest: 0.0, full: 1.0 }.value(&at(1, 1.0)), 0.0);
    }
    #[test]
    fn both_sides_of_a_crooked_wheel_reach_the_end() {
        let t = Turn { axis: 0, left: 0.1, centre: 0.45, right: 0.9 };
        assert_eq!([0.1, 0.45, 0.9].map(|v| t.value(&at(0, v))), [-1.0, 0.0, 1.0]);
        let back = Turn { axis: 0, left: 1.0, centre: 0.5, right: 0.0 };
        assert_eq!([0.0, 0.75].map(|v| back.value(&at(0, v))), [1.0, -0.5]);
    }
    #[test]
    fn steering_reaches_the_end_at_the_chosen_angle() {
        let t = Tune::default();
        assert!((t.steer(0.3) - 0.5).abs() < 1e-5 && t.steer(0.6) == 1.0 && t.steer(-1.0) == -1.0);
        let t = Tune { dead: 0.1, curve: 1.0, range: 900.0, lock: 900.0, invert: true, ..t };
        assert_eq!((t.steer(0.05).abs(), t.steer(1.0)), (0.0, -1.0));
        assert!((t.steer(-0.55) - 0.25).abs() < 1e-5);
    }
    #[test]
    fn a_pedal_that_wakes_up_at_its_other_end_is_not_pressed() {
        let mut r = Rest::default();
        r.see(0.0);
        r.see(0.0);
        r.see(1.0);
        assert_eq!(r.fit(1), Some(Fit { axis: 1, rest: 1.0, full: 0.0 }));
        let mut r = Rest::default();
        [0.0, 0.1, 0.9].into_iter().for_each(|v| r.see(v));
        assert_eq!(r.fit(1), Some(Fit { axis: 1, rest: 0.0, full: 1.0 }));
    }
    #[test]
    fn a_pedal_that_says_nothing_yet_is_not_pressed() {
        let mut r = Rest::default();
        r.see(0.5);
        assert_eq!(r.fit(1), None);
        r.see(0.97);
        r.see(0.1);
        assert_eq!(r.fit(1), Some(Fit { axis: 1, rest: 1.0, full: 0.0 }));
    }
}
