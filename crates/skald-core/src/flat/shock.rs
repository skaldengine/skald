//! Entwickeln des Bildes und Druckwellen: Ringe, die das fertige Bild verbiegen, während sie größer werden.
use super::Plane;
use crate::world::World;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use skald_render::{FlatLook, SHOCKS};

/// `canvas:shock(pos, { … })`
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shock {
    #[serde(skip)]
    pub at: Vec2,
    #[serde(skip)]
    pub age: f32,
    /// 1 verschiebt das Bild am Ring um etwa einen halben Meter
    pub strength: f32,
    /// Halbmesser am Ende in Metern, und nach so vielen Sekunden ist er erreicht
    pub size: f32,
    pub secs: f32,
}
impl Default for Shock {
    fn default() -> Self {
        Self { at: Vec2::ZERO, age: 0.0, strength: 1.0, size: 5.0, secs: 0.5 }
    }
}
impl Shock {
    /// Halbmesser und Stärke in diesem Augenblick: erst schnell, dann langsam, und dabei schwächer
    fn now(&self) -> [f32; 2] {
        let k = (self.age / self.secs.max(1e-3)).clamp(0.0, 1.0);
        [self.size * (1.0 - (1.0 - k).powi(2)), self.strength * (1.0 - k)]
    }
}
impl World {
    pub(super) fn step_shocks(&mut self) {
        let dt = self.dt;
        if let Some(p) = &mut self.flat {
            p.shocks.iter_mut().for_each(|s| s.age += dt);
            p.shocks.retain(|s| s.age < s.secs);
        }
    }
}
/// `eye`: Bildmitte auf der Ebene des Spiels
pub(super) fn look(p: &Plane, eye: Vec2) -> FlatLook {
    let l = &p.desc.canvas.look;
    let mut shocks = [[0.0; 4]; SHOCKS];
    // Die neuesten
    let new = p.shocks.iter().rev().take(SHOCKS);
    let count = new.len();
    for (to, s) in shocks.iter_mut().zip(new) {
        let (at, [r, k]) = (s.at - eye, s.now());
        *to = [at.x, at.y, r, k];
    }
    FlatLook {
        shadows: l.shadows,
        exposure: l.exposure,
        lights: l.lights,
        contrast: l.contrast,
        saturation: l.saturation,
        bloom: l.bloom,
        bloom_from: l.bloom_from,
        vignette: l.vignette,
        grain: l.grain,
        fringe: l.fringe,
        heat: l.heat,
        mosaic: l.mosaic,
        scan: l.scan,
        bend: l.bend,
        flash: l.flash,
        iris_at: l.iris_at.map_or([0.0; 2], |a| (Vec2::from(a) - eye).into()),
        iris: l.iris,
        shock_count: count as u32,
        shocks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shock_grows_and_fades() {
        let at = |age: f32| Shock { age, ..Default::default() }.now();
        assert_eq!((at(0.0), at(0.5)), ([0.0, 1.0], [5.0, 0.0]));
        assert!(at(0.25)[0] > 2.5 && at(0.25)[1] == 0.5);
    }
}
