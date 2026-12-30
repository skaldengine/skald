mod bricks;
mod mouth;
mod nets;
mod room;
mod shell;
mod skin;

pub use nets::Shell;
pub(crate) use room::gather;

use crate::{
    desc::{VolumeDesc, VolumeKind},
    land::{Land, Use},
    noise::hash,
    tile::{QUADS, SIDE},
};
use anyhow::Result;
use glam::{Vec2, Vec3, Vec3Swizzles};
use mouth::{INNER, Mouth};

#[derive(Clone, Debug)]
pub struct Volume {
    pub desc: VolumeDesc,
    points: Vec<[f32; 4]>,
    pub lo: Vec3,
    pub hi: Vec3,
    seed: u32,
    mouth: Mouth,
    with: Vec<usize>,
}
const RIM: f32 = 1.6;

impl Volume {
    pub fn new(d: &VolumeDesc, seed: u32, ground: impl Fn(Vec2) -> f32 + Sync) -> Result<Self> {
        let mut points = d.points()?;
        if d.above {
            points.iter_mut().for_each(|p| p[1] += ground(Vec2::new(p[0], p[2])));
        }
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for p in &points {
            let r = p[3] * (1.0 + d.rough * 0.5) + d.soft + RIM;
            let c = Vec3::new(p[0], p[1], p[2]);
            let r = Vec3::new(r, r * d.tall.max(0.2), r);
            (lo, hi) = (lo.min(c - r), hi.max(c + r));
        }
        let mut v = Self { desc: d.clone(), points, lo, hi, seed, mouth: Mouth::default(), with: vec![] };
        if v.hollow() {
            v.mouth = Mouth::new(&v, |p| v.over(p) && v.opens(p.extend(ground(p)).xzy()));
            for p in v.mouth.around() {
                let p = p.extend(ground(p)).xzy();
                (v.lo, v.hi) = (v.lo.min(p - 1.0), v.hi.max(p + 1.0));
            }
        }
        Ok(v)
    }
    pub fn hollow(&self) -> bool {
        self.desc.kind == VolumeKind::Cave
    }
    fn lone(&self) -> bool {
        self.points.len() == 1 || self.desc.kind == VolumeKind::Rock
    }
    fn tube(&self, p: Vec3) -> f32 {
        let tall = self.desc.tall.max(0.2);
        let flat = |v: Vec3| Vec3::new(v.x, v.y / tall, v.z);
        let q = flat(p);
        let (mut d, mut near, mut floor) = (f32::MAX, f32::MAX, f32::MIN);
        let single = self.lone();
        let count = if single { self.points.len() } else { self.points.len() - 1 };
        for i in 0..count {
            let a = self.points[i];
            let b = if single { a } else { self.points[i + 1] };
            let (pa, pb) = (flat(Vec3::new(a[0], a[1], a[2])), flat(Vec3::new(b[0], b[1], b[2])));
            let ab = pb - pa;
            let t = ((q - pa).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let r = a[3] + (b[3] - a[3]) * t;
            let one = (q - pa - ab * t).length() - r;
            if one < near {
                (near, floor) = (one, a[1] + (b[1] - a[1]) * t - r * tall * self.desc.floor);
            }
            d = soft_min(d, one, self.desc.soft * 0.6);
        }
        let r = self.points[0][3].max(0.1);
        let k = self.desc.rough * r;
        if d > k + self.desc.soft + RIM {
            return d;
        }
        d += (fbm3(p / (r * 1.1), self.seed) * 0.5 + fbm3(p / (r * 0.3), self.seed ^ 77) * 0.16) * k;
        if self.hollow() && self.desc.floor < 1.0 {
            let up = p.y - floor - fbm3(Vec3::new(p.x, 0.0, p.z) / 2.6, self.seed ^ 5) * 0.12 * self.desc.rough;
            d = -soft_min(-d, up, 0.8);
        }
        d
    }
    pub fn away(&self, p: Vec2) -> f32 {
        if self.hollow() { self.mouth.away(p) } else { f32::MAX }
    }
    pub(crate) fn beside(&self, p: Vec3) -> f32 {
        let far = self.away(p.xz());
        if far < 1e5 { far.max(self.tube(p)) } else { far }
    }
    pub fn floor(&self, p: Vec2) -> Option<f32> {
        if !self.hollow() || p.cmplt(self.lo.xz()).any() || p.cmpgt(self.hi.xz()).any() {
            return None;
        }
        let air = |y: f32| self.tube(Vec3::new(p.x, y, p.y)) < 0.0;
        const STEP: f32 = 0.4;
        let count = ((self.hi.y - self.lo.y) / STEP) as usize;
        let k = (1..=count).find(|k| air(self.lo.y + *k as f32 * STEP))?;
        let (mut a, mut b) = (self.lo.y + (k - 1) as f32 * STEP, self.lo.y + k as f32 * STEP);
        for _ in 0..6 {
            let mid = (a + b) * 0.5;
            if air(mid) { b = mid } else { a = mid }
        }
        air(b + 0.8).then_some(b)
    }
    pub fn room(&self, p: Vec2) -> Option<[f32; 2]> {
        let inside = |y: &f32| self.tube(Vec3::new(p.x, *y, p.y)) < 0.0;
        let all = || (0..).map(|k| self.lo.y + k as f32 * 0.05).take_while(|y| *y < self.hi.y);
        let over = p.cmpge(self.lo.xz()).all() && p.cmple(self.hi.xz()).all();
        let floor = all().find(inside).filter(|_| over && self.hollow())?;
        Some([floor, all().filter(inside).last()?])
    }
    pub fn opens(&self, p: Vec3) -> bool {
        self.hollow() && p.cmpge(self.lo).all() && p.cmple(self.hi).all() && self.tube(p) < -0.05
    }
    fn under(&self, p: Vec2, y: f32) -> Option<f32> {
        if !self.hollow() || p.cmplt(self.lo.xz()).any() || p.cmpgt(self.hi.xz()).any() {
            return None;
        }
        const STEP: f32 = 0.05;
        let down = (1..).map(|k| y - k as f32 * STEP);
        down.take_while(|y| *y > self.lo.y && self.tube(Vec3::new(p.x, *y, p.y)) < 0.0).last()
    }
}
fn soft_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 || a == f32::MAX || b == f32::MAX {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
fn noise3(p: Vec3, seed: u32) -> f32 {
    let c = p.floor();
    let f = p - c;
    let u = f * f * (3.0 - 2.0 * f);
    let v = |i: i32, j: i32, k: i32| {
        let s = seed.wrapping_add(((c.z as i32).wrapping_add(k) as u32).wrapping_mul(0x9E37_79B1));
        (hash((c.x as i32).wrapping_add(i), (c.y as i32).wrapping_add(j), s) >> 8) as f32 / 8_388_608.0 - 1.0
    };
    let x = |j, k| v(0, j, k) + (v(1, j, k) - v(0, j, k)) * u.x;
    let y = |k| x(0, k) + (x(1, k) - x(0, k)) * u.y;
    y(0) + (y(1) - y(0)) * u.z
}
fn fbm3(p: Vec3, seed: u32) -> f32 {
    (0..3).fold((0.0, p, 0.57), |(s, q, a), k| (s + noise3(q, seed + k) * a, q * 2.03 + 5.3, a * 0.5)).0
}

impl Land {
    pub fn den(&self, p: Vec2) -> Option<f32> {
        let mut y = self.volumes.iter().find_map(|v| v.floor(p))?;
        while let Some(low) = self.volumes.iter().find_map(|v| v.under(p, y)) {
            y = low;
        }
        Some(y)
    }
    pub fn open(&self, p: Vec2) -> bool {
        let near = |v: &&Volume| p.cmpge(v.lo.xz()).all() && p.cmple(v.hi.xz()).all() && v.hollow();
        let mut all = self.volumes.iter().filter(near).peekable();
        if all.peek().is_none() {
            return false;
        }
        let h = self.height(p, self.desc.cell, Use::Walk);
        all.any(|v| v.opens(Vec3::new(p.x, h, p.y)))
    }
    pub(crate) fn holes(&self, lo: Vec2, cell: f32) -> Vec<u32> {
        if cell > 2.5 {
            return vec![];
        }
        let hi = lo + cell * QUADS as f32;
        let near = |v: &&Volume| v.hollow() && v.lo.xz().cmple(hi).all() && v.hi.xz().cmpge(lo).all();
        let all: Vec<&Volume> = self.volumes.iter().filter(near).collect();
        if all.is_empty() {
            return vec![];
        }
        let open: Vec<bool> = (0..SIDE * SIDE)
            .map(|k| {
                let p = lo + Vec2::new((k % SIDE) as f32, (k / SIDE) as f32) * cell;
                all.iter().any(|v| v.mouth.away(p) < INNER)
            })
            .collect();
        (0..QUADS * QUADS)
            .filter(|f| {
                let k = f / QUADS * SIDE + f % QUADS;
                open[k] && open[k + 1] && open[k + SIDE] && open[k + SIDE + 1]
            })
            .map(|f| f as u32)
            .collect()
    }
}

#[cfg(test)]
mod tests;
