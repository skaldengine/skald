//! Halme und Blätter für die Fernsicht: so lange je zwei zusammenlegen, bis jeder groß genug ist, um einzeln zu zählen.
use super::{FEW, blade::Blade, by_place, merge::Merger};
use crate::mesh::{Mesh, Vertex};
use glam::Vec3;

/// `parts`: lose Teile, `size`: So groß soll einer mindestens sein, in Metern. Neue Ecken und ihre Dreiecke
pub(in crate::mesh) fn fewer(parts: &[Vec<u32>], verts: &[Vertex], cards: bool, size: f32) -> (Vec<Vertex>, Vec<u32>) {
    let base: Vec<Blade> = parts.iter().map(|p| Blade::of(p, verts, cards)).collect();
    let at: Vec<Vec3> = base.iter().map(|b| (b.root + b.tip) * 0.5).collect();
    let mut order: Vec<u32> = (0..base.len() as u32).collect();
    by_place(&mut order, &at);
    let mut all: Vec<Blade> = order.iter().map(|i| base[*i as usize]).collect();
    let mut merger = Merger { seed: 0x9E37_79B9, skinned: false };
    let small = |all: &[Blade]| {
        let sum: f32 = all.iter().map(|b| (b.root.distance(b.tip) * b.width).max(0.0).sqrt()).sum();
        sum < size * all.len() as f32
    };
    while all.len() > FEW && small(&all) {
        all = merger.halve(&all).0;
    }
    let mut out = Mesh { vertices: verts.to_vec(), ..Default::default() };
    let mut idx = vec![];
    for b in &all {
        b.draw(&mut out, &mut idx);
    }
    let first = verts.len() as u32;
    (out.vertices.split_off(verts.len()), idx.into_iter().map(|i| i - first).collect())
}
