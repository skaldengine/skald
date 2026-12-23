//! 2D-Szenen in Worten: wem welcher Bildpunkt gehört, was um eine Figur herum liegt und welche Fehler es nur dort gibt.
pub mod around;
pub mod faults;
pub mod owner;
pub mod place;
pub mod tiles;

use glam::Vec2;
use skald_core::world::{Entity, World};

/// Mitte und halbe Größe eines Körpers
pub fn middle(e: &Entity) -> Option<(Vec2, Vec2)> {
    e.box2().map(|(lo, hi)| ((lo + hi) * 0.5, (hi - lo) * 0.5))
}
/// Wie viele Meter über dem Boden etwas schwebt, und worauf es stünde. `None`: Weit und breit kein Boden
pub fn above(w: &World, e: &Entity, far: f32) -> Option<f32> {
    let (mid, half) = middle(e)?;
    // Drei Strahlen: Mitte und beide Ecken, wer mit einer Ecke steht, der steht
    let x = [0.0, -half.x + 0.02, half.x - 0.02];
    let down = |x: f32| w.ray2(mid + Vec2::new(x, 0.0), Vec2::NEG_Y, far + half.y, e.id);
    x.iter().filter_map(|x| down(*x)).map(|h| h.2 - half.y).min_by(f32::total_cmp)
}
