use glam::Vec2;
use std::{collections::VecDeque, mem::replace, ops::Range};

pub const CELL: [f32; 2] = [0.10, 0.05];
pub const WIDE: u32 = 8192;
const KEPT: usize = 2048;
const STEP: f32 = 0.12;
const EASE: f32 = 0.4;
const NONE: [u32; 4] = [u32::MAX, u32::MAX, 0, 0];

#[derive(Clone, Debug)]
pub struct Rubber {
    pub data: Vec<u8>,
    pub high: u32,
    pub band: u32,
    pub len: f32,
    pub half: f32,
    pub version: u64,
    pub changed: VecDeque<[u32; 4]>,
}
#[derive(Clone, Copy, Debug)]
pub struct Skid {
    pub at: Vec2,
    pub dark: f32,
    way: Vec2,
}
struct Piece {
    back: Vec2,
    way: Vec2,
    far: f32,
    soft: f32,
    half: f32,
    dark: [f32; 2],
}
impl Skid {
    pub fn new(at: Vec2, dark: f32) -> Self {
        Self { at, dark, way: Vec2::ZERO }
    }
}
fn cells(low: f32, high: f32, cell: f32, end: f32) -> Range<u32> {
    (low / cell).floor() as u32..(high / cell).ceil().min(end) as u32
}
fn strength(dark: f32) -> (f32, f32) {
    let x = ((dark - 0.2) / 0.4).clamp(0.0, 1.0);
    let hard = x * x * (3.0 - 2.0 * x);
    let faint = (40.0 * dark - 0.8).max(0.0);
    (faint + (170.0 + 40.0 * dark - faint) * hard, 90.0 + 120.0 * hard)
}
fn grain(i: u32, y: u32) -> f32 {
    0.7 + 0.3 * (((i.wrapping_mul(2654435761) ^ y.wrapping_mul(40503)) >> 13) % 8) as f32 / 7.0
}
impl Rubber {
    pub fn new(len: f32, half: f32) -> Self {
        let long = (len / CELL[0]).ceil() as u32;
        let band = (half * 2.0 / CELL[1]).ceil() as u32;
        let high = long.div_ceil(WIDE) * band;
        Self { data: vec![0; (WIDE * high) as usize], high, band, len, half, version: 1, changed: VecDeque::new() }
    }
    pub fn lay(&mut self, from: Skid, to: Vec2, width: f32, dark: f32) -> Skid {
        let lap = ((from.at.x - to.x) / self.len).round() * self.len;
        let go = Vec2::new(to.x + lap - from.at.x, to.y - from.at.y);
        let far = go.length();
        if far < STEP {
            return from;
        }
        let way = go / far;
        let dark = from.dark + (dark - from.dark) * (1.0 - (-far / EASE).exp());
        let back = if from.way.dot(way) > 0.0 { from.way } else { way };
        let soft = way.y.abs() * CELL[0] + way.x.abs() * CELL[1];
        let piece = Piece { back, way, far, soft, half: width * 0.5, dark: [from.dark, dark] };
        for turn in [0.0, self.len, -self.len] {
            self.fill(&piece, from.at + Vec2::X * turn, to + Vec2::X * (turn + lap));
        }
        Skid { at: to, way, dark }
    }
    pub fn read(&self, s: f32, t: f32) -> u8 {
        let (i, y) = ((s / CELL[0]) as u32, ((t + self.half) / CELL[1]) as u32);
        self.data[((i / WIDE * self.band + y) * WIDE + i % WIDE) as usize]
    }
    fn fill(&mut self, p: &Piece, a: Vec2, b: Vec2) {
        let reach = p.half + p.soft * 0.5;
        let (low, high) = (a.min(b) - reach, a.max(b) + reach);
        let long = cells(low.x, high.x, CELL[0], (self.len / CELL[0]).ceil());
        let rows = cells(low.y + self.half, high.y + self.half, CELL[1], self.band as f32);
        let (mut part, mut last) = (NONE, long.start / WIDE);
        for i in long {
            let (x, row) = (i % WIDE, i / WIDE);
            if replace(&mut last, row) != row {
                self.note(replace(&mut part, NONE));
            }
            for y in rows.clone() {
                let at = Vec2::new((i as f32 + 0.5) * CELL[0], (y as f32 + 0.5) * CELL[1] - self.half);
                let off = p.way.perp_dot(at - a).abs();
                if off >= reach || (at - a).dot(p.back) < 0.0 || (at - b).dot(p.way) >= 0.0 {
                    continue;
                }
                let f = ((at - a).dot(p.way) / p.far).clamp(0.0, 1.0);
                let (much, most) = strength(p.dark[0] + (p.dark[1] - p.dark[0]) * f);
                let edge = 0.62 + 0.38 * (off / p.half).min(1.0);
                let v = much * ((reach - off) / p.soft).min(1.0) * edge * grain(i, y);
                let y = row * self.band + y;
                let c = &mut self.data[(y * WIDE + x) as usize];
                let more = (v * (1.0 - *c as f32 / most).max(0.0)) as u8;
                if more > 0 {
                    *c = c.saturating_add(more);
                    part = [part[0].min(x), part[1].min(y), part[2].max(x + 1), part[3].max(y + 1)];
                }
            }
        }
        self.note(part);
    }
    fn note(&mut self, part: [u32; 4]) {
        if part[0] < part[2] {
            self.version += 1;
            if self.changed.len() == KEPT {
                self.changed.pop_front();
            }
            self.changed.push_back(part);
        }
    }
    pub fn since(&self, version: u64) -> Option<impl Iterator<Item = [u32; 4]> + '_> {
        let n = self.version.checked_sub(version)? as usize;
        (n <= self.changed.len()).then(|| self.changed.iter().skip(self.changed.len() - n).copied())
    }
    pub fn cut(&self, [x0, y0, x1, y1]: [u32; 4]) -> Vec<u8> {
        let row = |y: u32| &self.data[(y * WIDE + x0) as usize..(y * WIDE + x1) as usize];
        (y0..y1).flat_map(row).copied().collect()
    }
}

#[cfg(test)]
mod tests;
