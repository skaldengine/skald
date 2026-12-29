mod build;
mod find;
mod meet;
mod seek;
#[cfg(test)]
mod tests;

pub(crate) use build::{blur, curve};
pub(crate) use meet::Meet;
pub(crate) use seek::Seek;

use glam::{Vec2, Vec3, Vec3Swizzles};

pub const STEP: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub pos: Vec3,
    pub dir: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub width: f32,
    pub bank: f32,
    pub curve: f32,
    pub grade: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub s: f32,
    pub side: f32,
    pub away: f32,
}
#[derive(Clone, Copy, Debug)]
struct Point {
    pos: Vec3,
    width: f32,
    bank: f32,
    curve: f32,
}
#[derive(Clone, Copy, Debug)]
struct Block {
    mid: Vec2,
    r: f32,
    width: f32,
}
#[derive(Clone, Debug)]
pub struct Way {
    points: Vec<Point>,
    blocks: Vec<Block>,
    groups: Vec<Block>,
    step: f32,
    closed: bool,
}

impl Way {
    pub fn length(&self) -> f32 {
        (self.points.len() - 1) as f32 * self.step
    }
    pub fn closed(&self) -> bool {
        self.closed
    }
    pub fn widest(&self) -> f32 {
        self.blocks.iter().map(|b| b.width).fold(0.0, f32::max)
    }
    pub(crate) fn circles(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        self.blocks.iter().map(|b| (b.mid, b.r))
    }
    pub(crate) fn bounds(&self) -> (Vec2, Vec2) {
        let grow = |(lo, hi): (Vec2, Vec2), (mid, r): (Vec2, f32)| (lo.min(mid - r), hi.max(mid + r));
        self.circles().fold((Vec2::MAX, Vec2::MIN), grow)
    }
    pub fn step(&self) -> f32 {
        self.step
    }
    pub fn points(&self) -> impl Iterator<Item = Spot> + '_ {
        (0..self.points.len()).map(|i| self.at(i as f32 * self.step))
    }
    pub fn wrap(&self, s: f32) -> f32 {
        if self.closed { s.rem_euclid(self.length()) } else { s.clamp(0.0, self.length()) }
    }
    pub fn ahead(&self, a: f32, b: f32) -> f32 {
        let l = self.length();
        if self.closed { (b - a + l * 0.5).rem_euclid(l) - l * 0.5 } else { b - a }
    }
    fn part(&self, s: f32) -> (usize, f32) {
        let t = self.wrap(s) / self.step;
        let i = (t as usize).min(self.points.len() - 2);
        (i, t - i as f32)
    }
    pub fn at(&self, s: f32) -> Spot {
        let (i, t) = self.part(s);
        let n = self.points.len();
        let dir = |i: usize| {
            let (a, b) = if self.closed {
                (if i == 0 { n - 2 } else { i - 1 }, if i == n - 1 { 1 } else { i + 1 })
            } else {
                (i.saturating_sub(1), (i + 1).min(n - 1))
            };
            (self.points[b].pos - self.points[a].pos).normalize_or(Vec3::NEG_Z)
        };
        let (a, b) = (self.points[i], self.points[i + 1]);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let d = dir(i).lerp(dir(i + 1), t).normalize_or(Vec3::NEG_Z);
        let bank = mix(a.bank, b.bank);
        let flat = d.cross(Vec3::Y).normalize_or(Vec3::X);
        let (sin, cos) = bank.to_radians().sin_cos();
        let right = flat * cos - flat.cross(d) * sin;
        let level = d.xz().length().max(1e-4);
        Spot {
            pos: a.pos.lerp(b.pos, t),
            dir: d,
            right,
            up: right.cross(d),
            width: mix(a.width, b.width),
            bank,
            curve: mix(a.curve, b.curve),
            grade: d.y / level,
        }
    }
}
