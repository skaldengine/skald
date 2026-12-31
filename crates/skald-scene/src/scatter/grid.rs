use super::Placed;
use glam::{Vec2, Vec3Swizzles};
use std::collections::HashMap;

pub(super) struct Grid {
    size: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}
impl Grid {
    pub fn new(size: f32) -> Self {
        Self { size: size.max(0.01), cells: HashMap::new() }
    }
    fn cell(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.size).floor() as i32, (p.y / self.size).floor() as i32)
    }
    pub fn add(&mut self, p: Vec2, nr: u32) {
        self.cells.entry(self.cell(p)).or_default().push(nr);
    }
    pub fn crowded(&self, all: &[Placed], p: Vec2, scale: f32, spacing: f32) -> bool {
        let g = self.cell(p);
        let close = |q: &u32| {
            let q = &all[*q as usize];
            q.pos.xz().distance(p) < spacing * 0.5 * (scale + q.scale)
        };
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (g.0 + i, g.1 + j)));
        near.filter_map(|c| self.cells.get(&c)).any(|c| c.iter().any(close))
    }
}
