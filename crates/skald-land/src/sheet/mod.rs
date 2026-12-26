mod along;
mod parts;
mod stones;
mod sweep;
#[cfg(test)]
mod tests;
mod wires;

pub use along::Stand;

use crate::{land::Land, line::Line};
use glam::{Vec2, Vec3};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub pos: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub ink: [u8; 2],
}
pub const PLAIN: [u8; 2] = [255, 128];
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub name: String,
    pub material: String,
    pub origin: Vec3,
    pub points: Vec<Point>,
    pub tris: Vec<[u32; 3]>,
    pub solid: bool,
    pub hidden: bool,
}
const PIECE: f32 = 48.0;

impl Land {
    pub fn sheets(&self) -> Vec<Sheet> {
        let own: Vec<&Line> = self.lines.iter().filter(|l| l.river.is_none()).collect();
        let all: Vec<Vec<Sheet>> = own.par_iter().map(|l| self.of_line(l)).collect();
        all.into_iter().flatten().filter(|s| !s.tris.is_empty()).collect()
    }
    fn of_line(&self, l: &Line) -> Vec<Sheet> {
        let mut out = vec![];
        parts::surface(self, l, &mut out);
        parts::kerbs(l, &mut out);
        parts::profile(l, &mut out);
        wires::wires(self, l, &mut out);
        for (k, b) in l.bridges.iter().enumerate() {
            out.push(self.bridge(l, k, *b));
        }
        out
    }
}
fn pieces(from: f32, to: f32, at: &[f32]) -> Vec<[f32; 2]> {
    let n = ((to - from) / PIECE).ceil().max(1.0) as usize;
    let mut cut: Vec<f32> = (0..=n).map(|k| from + (to - from) * k as f32 / n as f32).collect();
    cut.extend(at.iter().copied().filter(|s| (from + 1.0..to - 1.0).contains(s)));
    cut.sort_by(f32::total_cmp);
    cut.dedup_by(|b, a| *b - *a < 1.0);
    if cut.len() < 2 {
        return vec![[from, to]];
    }
    *cut.last_mut().unwrap() = to;
    cut.windows(2).map(|w| [w[0], w[1]]).collect()
}
