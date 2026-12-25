use super::Pilot;
use crate::track::{Pit, Road};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    pub stand: u32,
    pub on: bool,
    pub there: bool,
    pub go: bool,
}

const OUT: f32 = 5.0;
impl Road {
    pub(super) fn run_out(&self, s: f32, nose: f32) -> Option<f32> {
        let out = !self.desc.closed && self.from_start(s) > self.goal();
        out.then(|| (2.0 * OUT * (self.len - s - nose - 2.0).max(0.0)).sqrt())
    }
    pub(super) fn beyond(&self, p: Vec3) -> bool {
        let e = self.at(self.len);
        let d = Vec2::new(p.x - e.p.x, p.z - e.p.z);
        !self.desc.closed && d.dot(e.t) > 0.0 && d.length() < 300.0
    }
}
impl Pilot {
    pub(super) fn halt(&mut self, r: &Road, s: f32, v: f32) -> Option<(Pit, Stop)> {
        let (p, mut stop) = (r.pit()?, self.stop?);
        let x = p.along(r, s);
        if !stop.on {
            if p.missed(x) {
                return None;
            }
            stop.on = true;
        } else if stop.go && p.past(x) {
            self.stop = None;
            return None;
        }
        stop.there = !stop.go && p.before(x, stop.stand) && v.abs() < 0.5;
        self.stop = Some(stop);
        Some((p, stop))
    }
}
