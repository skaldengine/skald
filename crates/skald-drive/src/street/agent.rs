use super::net::Net;
use glam::Vec3;

pub const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub long: f32,
    pub half: f32,
    pub pull: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub kind: u16,
    pub link: u32,
    pub prev: u32,
    pub next: u32,
    pub s: f32,
    pub v: f32,
    pub aside: f32,
    pub wait: f32,
    pub held: f32,
    pub goes: bool,
    pub temper: f32,
    pub horn: f32,
    pub dice: u64,
    pub loose: bool,
}
impl Agent {
    pub(super) fn new(kind: u16, link: u32, s: f32, mut dice: u64) -> Self {
        let temper = 0.86 + 0.26 * roll(&mut dice);
        let (prev, next) = (NONE, NONE);
        Self {
            kind,
            link,
            prev,
            next,
            s,
            v: 0.0,
            aside: 0.0,
            wait: 0.0,
            held: 0.0,
            goes: false,
            temper,
            horn: 0.0,
            dice,
            loose: false,
        }
    }
    pub(super) fn roll(&mut self) -> f32 {
        roll(&mut self.dice)
    }
    pub fn spot(&self, net: &Net, by: f32) -> (Vec3, Vec3) {
        let link = &net.links[self.link as usize].path;
        let s = self.s + by;
        let over = s - link.len;
        let (p, d) = if s < 0.0 && self.prev != NONE {
            let l = &net.links[self.prev as usize].path;
            l.at((l.len + s).max(0.0))
        } else if over > 0.0 && self.next != NONE {
            net.links[self.next as usize].path.at(over)
        } else {
            link.at(s)
        };
        (p + super::path::right(d) * self.aside, d)
    }
    pub(super) fn choose(&mut self, net: &Net) {
        let all = &net.links[self.link as usize].next;
        let weight = |l: &u32| {
            let l = &net.links[*l as usize];
            let to = l.next.first().is_none_or(|n| net.links[*n as usize].blind);
            if to { 0.12 } else { 1.0 }
        };
        let sum: f32 = all.iter().map(weight).sum();
        let mut left = self.roll() * sum;
        self.next = NONE;
        for l in all {
            self.next = *l;
            left -= weight(l);
            if left <= 0.0 {
                break;
            }
        }
    }
}
pub(super) fn roll(d: &mut u64) -> f32 {
    *d = d.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*d >> 33) as f32 / (1u64 << 31) as f32).min(0.999_999)
}
