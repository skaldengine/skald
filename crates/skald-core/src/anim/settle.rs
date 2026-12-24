//! Weiche Übergänge: Springt das Ziel eines Körperteils, bleibt er, wo er war, und der Abstand klingt ab (Inertialisierung).
//! Das kostet keine zweite Haltung und geht in jedem Augenblick, auch mitten im vorigen Übergang.
use glam::{Quat, Vec3};

pub(super) const HIPS: usize = 0;
pub(super) const SPINE: usize = 1;
pub(super) const CHEST: usize = 2;
pub(super) const HAND: usize = 3;
pub(super) const FOOT: usize = 5;
pub(super) const WRIST: usize = 7;
const PARTS: usize = 9;
/// Je größer, desto schneller ist ein Übergang vorbei, 1/s
const RATE: f32 = 13.0;

#[derive(Clone, Debug)]
pub(super) struct Settle {
    /// Was zuletzt zu sehen war
    last: [(Quat, Vec3); PARTS],
    off: [(Quat, Vec3); PARTS],
    t: f32,
    /// In diesem Bild beginnt ein Übergang
    begins: bool,
    asked: bool,
    drift: Vec3,
}
impl Default for Settle {
    fn default() -> Self {
        let none = [(Quat::IDENTITY, Vec3::ZERO); PARTS];
        Self { last: none, off: none, t: 9.0, begins: false, asked: false, drift: Vec3::ZERO }
    }
}
impl Settle {
    pub fn ask(&mut self) {
        self.asked = true;
    }
    /// Beginn eines Bildes. `drift`: so weit hat sich die Figur bewegt. `true`: Ein Übergang beginnt
    pub fn begin(&mut self, dt: f32, drift: Vec3, fresh: bool) -> bool {
        self.begins = std::mem::take(&mut self.asked) && !fresh;
        self.t = if self.begins {
            0.0
        } else if fresh {
            9.0
        } else {
            self.t + dt
        };
        self.drift = drift;
        self.begins
    }
    /// `firm`: so fest hat der Körperteil schon neuen Halt, 0..1. Dort bleibt nichts vom Alten
    pub fn ease(&mut self, part: usize, now: (Quat, Vec3), firm: f32) -> (Quat, Vec3) {
        if self.begins {
            let (q, p) = self.last[part];
            let turn = q * now.0.inverse();
            self.off[part] = (if turn.w < 0.0 { -turn } else { turn }, p + self.drift - now.1);
        }
        let x = RATE * self.t;
        let k = (1.0 + x) * (-x).exp() * (1.0 - firm);
        let out = if k > 1e-3 {
            let (q, p) = self.off[part];
            (Quat::IDENTITY.slerp(q, k) * now.0, now.1 + p * k)
        } else {
            now
        };
        self.last[part] = out;
        out
    }
    /// Das war zuletzt zu sehen, auch wenn es ein anderer gerechnet hat
    pub fn last(&mut self, part: usize, was: (Quat, Vec3)) {
        self.last[part] = was;
    }
    /// Läuft gerade ein Übergang?
    pub fn busy(&self) -> bool {
        RATE * self.t < 8.0
    }
    pub fn turn(&mut self, part: usize, now: Quat) -> Quat {
        self.ease(part, (now, Vec3::ZERO), 0.0).0
    }
    pub fn shift(&mut self, by: Vec3) {
        self.last.iter_mut().for_each(|l| l.1 += by);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jumps_become_glides() {
        let mut s = Settle::default();
        let dt = 1.0 / 60.0;
        let mut old = Vec3::ZERO;
        for k in 0..90 {
            if k == 30 {
                s.ask();
            }
            s.begin(dt, Vec3::ZERO, k == 0);
            let to = if k < 30 { Vec3::ZERO } else { Vec3::X };
            let turn = Quat::from_rotation_y(to.x);
            let (q, p) = s.ease(HAND, (turn, to), 0.0);
            assert!(p.distance(old) < 0.09, "{k}: {p}");
            assert!((q.to_axis_angle().1 - p.x).abs() < 1e-3);
            old = p;
        }
        assert!(old.distance(Vec3::X) < 1e-2);
    }
}
