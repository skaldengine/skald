//! Achterbaum eines Stücks Luft.
use glam::Vec3;

/// Stufen bis zum kleinsten Würfel
pub(super) const LEVELS: u32 = 5;
const FREE: u32 = u32::MAX;
const FULL: u32 = u32::MAX - 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    /// Je Knoten: frei, voll oder die Nummer des ersten von acht Kindern
    nodes: Vec<u32>,
}
fn child(low: Vec3, half: f32, k: usize) -> Vec3 {
    low + Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32) * half
}
impl Chunk {
    pub(super) fn new(hit: &dyn Fn(Vec3, f32) -> bool, size: f32) -> Self {
        let mut c = Self { nodes: vec![FREE] };
        c.grow(0, Vec3::ZERO, size, 0, hit);
        c
    }
    fn grow(&mut self, n: usize, low: Vec3, size: f32, level: u32, hit: &dyn Fn(Vec3, f32) -> bool) {
        if !hit(low, size) {
            return;
        }
        self.nodes[n] = FULL;
        if level == LEVELS {
            return;
        }
        let first = self.nodes.len();
        self.nodes.resize(first + 8, FREE);
        for k in 0..8 {
            self.grow(first + k, child(low, size * 0.5, k), size * 0.5, level + 1, hit);
        }
        if self.nodes[first..first + 8].iter().all(|c| *c == FULL) {
            self.nodes.truncate(first);
        } else {
            self.nodes[n] = first as u32;
        }
    }
    pub(super) fn touch(&self, low: Vec3, high: Vec3, size: f32, f: &mut dyn FnMut(u32, Vec3, f32)) {
        self.visit(0, Vec3::ZERO, size, low, high, f);
    }
    fn visit(&self, n: u32, at: Vec3, size: f32, low: Vec3, high: Vec3, f: &mut dyn FnMut(u32, Vec3, f32)) {
        if high.cmplt(at).any() || low.cmpge(at + size).any() {
            return;
        }
        match self.nodes[n as usize] {
            FULL => {}
            FREE => f(n, at, size),
            first => (0..8).for_each(|k| {
                self.visit(first + k as u32, child(at, size * 0.5, k), size * 0.5, low, high, f);
            }),
        }
    }
    pub fn bytes(&self) -> usize {
        self.nodes.len() * 4
    }
}
