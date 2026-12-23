//! Inhalt einer Kachel als Zahl: Gleiche Zutaten, gleiche Zahl, dann muss sie niemand neu bauen.
use crate::{Body, Mark, Raster};
use glam::Vec3;
use twox_hash::XxHash3_128;

/// Zählt hoch, wenn derselbe Ort ein anderes Netz ergeben würde als bisher
const VERSION: u32 = 1;

pub struct Key(XxHash3_128);

impl Key {
    pub fn new(b: &Body, r: &Raster, at: (i32, i32)) -> Self {
        let mut k = Self(XxHash3_128::new());
        k.num(VERSION as f32);
        [b.radius, b.height, b.step, b.slope, b.drop, b.leap, b.climb, b.wade, r.cell].iter().for_each(|v| k.num(*v));
        k.bytes(&(r.cells as u32).to_le_bytes());
        k.bytes(&at.0.to_le_bytes());
        k.bytes(&at.1.to_le_bytes());
        k
    }
    pub fn bytes(&mut self, b: &[u8]) {
        self.0.write(b);
    }
    pub fn num(&mut self, v: f32) {
        self.0.write(&v.to_le_bytes());
    }
    pub fn point(&mut self, v: Vec3) {
        [v.x, v.y, v.z].iter().for_each(|c| self.num(*c));
    }
    pub fn mark(&mut self, m: &Mark) {
        self.bytes(&[m.area]);
        [m.low, m.high].iter().for_each(|v| self.num(*v));
        self.bytes(bytemuck::cast_slice(&m.ring));
    }
    pub fn done(self) -> u128 {
        self.0.finish_128()
    }
}
