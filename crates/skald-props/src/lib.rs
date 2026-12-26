mod cut;
mod form;
pub mod forms;
mod kinds;
mod kit;
pub mod mats;
mod scene;
pub mod shapes;
mod stock;
#[cfg(test)]
mod tests;

pub use kit::{Part, Solid};
pub use stock::{ALL, Prop, find};

use anyhow::{Result, ensure};
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub seed: u32,
    pub wear: f32,
    pub size: Option<Vec3>,
}
impl Default for Want {
    fn default() -> Self {
        Self { seed: 1, wear: 0.4, size: None }
    }
}
pub struct Thing {
    pub parts: Vec<Part>,
    pub kg: f32,
}
pub const MOST: f32 = 4.0;

impl Prop {
    pub fn make(&self, w: &Want) -> Result<Thing> {
        let usual = Vec3::from(self.size);
        let size = w.size.unwrap_or(usual);
        ensure!((0.0..=1.0).contains(&w.wear), "The wear must be between 0 and 1, it is {}", w.wear);
        for (k, side) in ["wide", "high", "deep"].into_iter().enumerate() {
            let (lo, hi) = (usual[k] * self.least, usual[k] * MOST);
            ensure!(
                (lo..=hi).contains(&size[k]),
                "'{}' can be {lo:.2} to {hi:.2} m {side}, not {}. Take a size in between, or give the entity a scale",
                self.name,
                size[k]
            );
        }
        let mut k = kit::Kit::new(size, w.seed, w.wear);
        (self.make)(&mut k);
        let grown = (size / usual).element_product();
        Ok(Thing { parts: k.parts, kg: (self.kg * grown * 10.0).round() / 10.0 })
    }
}
impl Thing {
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let all = self.parts.iter().flat_map(|p| p.mesh.vertices.iter().map(move |v| Vec3::from(v.pos) + p.at));
        all.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }
    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.mesh.tri_material.len()).sum()
    }
    pub fn regroup(&mut self, group: &str) {
        let all = self.parts.iter_mut().flat_map(|p| &mut p.mesh.materials);
        all.for_each(|m| *m = format!("{group}_{m}"));
    }
    pub fn materials(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.parts.iter().flat_map(|p| p.mesh.materials.iter().map(String::as_str)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}
