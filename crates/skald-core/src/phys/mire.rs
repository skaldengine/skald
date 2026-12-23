//! Weicher Boden: Was auf dem Gelände liegt, sinkt nach seinem Gewicht je Fläche ein und kommt darin schwer voran.
use super::{Phys, g, layer::CAR, v};
use glam::{Vec2, Vec3};
use rapier3d::prelude::*;
use std::collections::{HashMap, HashSet};

/// Mit so vielen kg je m² sinkt etwas so tief ein, wie der Boden sagt
const LOAD: f32 = 400.0;
/// So schnell sinkt es, je Sekunde
const PACE: f32 = 8.0;
/// So sehr bremst Boden, in den etwas so tief eingesunken ist, wie es breit ist, je Sekunde
const DRAG: f32 = 14.0;

/// Wie eine Stelle nachgibt, in Metern
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Give {
    /// So tief sinkt ein, was darauf liegt
    pub soil: f32,
    /// So tief reicht der Schnee darüber. Er trägt nichts, hält aber auf und behält Spuren
    pub snow: f32,
}
/// Etwas, das den Boden gerade berührt und nachgeben lässt
#[derive(Clone, Copy, Debug)]
pub struct Press {
    /// Wer es ist, solange er da ist
    pub key: u32,
    pub pos: Vec3,
    /// Halbe Breite entlang x und z
    pub half: Vec2,
    /// Tiefe des Abdrucks
    pub deep: f32,
}

impl Phys {
    /// Vor dem Rechenschritt: Was wach auf dem Gelände liegt, sinkt ein Stück weiter ein. `give` sagt, wie die Stelle
    /// nachgibt. Was schläft, bleibt so tief, wie es ist
    pub fn mire(&mut self, dt: f32, mut give: impl FnMut(Vec3) -> Give) -> Vec<Press> {
        let old = std::mem::take(&mut self.apart.sink);
        let (mut on, mut seen, mut under) = (vec![], HashSet::new(), HashMap::<RigidBodyHandle, f32>::new());
        for tile in self.soil.values() {
            for pair in self.w.narrow_phase.contact_pairs_with(*tile).filter(|p| p.has_any_active_contact()) {
                let h = if pair.collider1 == *tile { pair.collider2 } else { pair.collider1 };
                let Some(c) = self.w.colliders.get(h) else { continue };
                let body = c.parent().and_then(|b| Some((b, self.w.bodies.get(b)?)));
                let Some((b, body)) = body.filter(|b| b.1.is_dynamic()) else { continue };
                // Autos fühlen den Boden selbst, und an der Grenze zweier Kacheln zählt jeder einmal
                if c.collision_groups().memberships.contains(CAR) || !seen.insert(h) {
                    continue;
                }
                if body.is_sleeping() {
                    self.apart.sink.extend(old.get(&h).map(|s| (h, *s)));
                    continue;
                }
                let a = c.compute_aabb();
                let (low, high) = (g(a.mins), g(a.maxs));
                let half = Vec2::new(high.x - low.x, high.z - low.z) * 0.5;
                *under.entry(b).or_default() += half.x * half.y * 4.0;
                on.push((h, b, (low + high) * 0.5, half));
            }
        }
        let mut out = vec![];
        for (h, b, pos, half) in on {
            let to = give(pos);
            let was = old.get(&h).copied().unwrap_or_default();
            if to == Give::default() && was < 1e-3 {
                continue;
            }
            let (c, body) = (&self.w.colliders[h], &mut self.w.bodies[b]);
            let weight = (body.mass() / under[&b].max(1e-4) / LOAD).sqrt().clamp(0.2, 1.4);
            // Dünnes fiele sonst durch die Fläche, die es trägt
            let thin = g(c.shape().compute_local_aabb().extents()).min_element() * 0.25;
            let goal = (to.soil * weight).min(thin);
            let sunk = was + (goal - was) * (1.0 - (-PACE * dt).exp());
            if sunk > 1e-4 {
                self.apart.sink.insert(h, sunk);
            }
            let deep = (sunk + to.snow * weight.min(1.0)) / half.max_element().max(0.1);
            let alone = body.colliders().len() == 1;
            let share = if alone { 1.0 } else { (c.mass() / body.mass().max(1e-4)).min(1.0) };
            let slow = (-DRAG * deep.min(1.0) * share * dt).exp();
            let vel = g(body.linvel()) * Vec3::new(slow, 1.0, slow);
            body.set_linvel(v(vel), false);
            body.set_angvel(v(g(body.angvel()) * slow), false);
            let deep = goal.max(to.snow * weight.min(1.0));
            out.push(Press { key: h.into_raw_parts().0, pos, half, deep });
        }
        if !self.apart.sink.is_empty() {
            for tile in self.soil.values() {
                let c = &mut self.w.colliders[*tile];
                if c.active_hooks().is_empty() {
                    c.set_active_hooks(ActiveHooks::MODIFY_SOLVER_CONTACTS);
                }
            }
        }
        out
    }
    /// Der Boden ist überall fest
    pub fn firm(&mut self) {
        self.apart.sink.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Height, scene::ColliderDesc};
    use glam::Quat;

    /// Eine Kiste mit 1 m Kante gleitet mit 4 m/s über ebenen Boden. Höhe ihrer Mitte und Weg danach
    fn slide(kg: f32, give: Give) -> (f32, f32) {
        let h = Height::new(65, -32.0, 1.0, vec![0.0; 65 * 65]);
        let (mut p, mut at) = (Phys::default(), Vec3::ZERO);
        let d = ColliderDesc { shape: "box".into(), size: vec![0.5; 3], ..Default::default() };
        p.dynamic(5, &d, "", Vec3::Y * 0.5, Quat::IDENTITY, Vec3::ONE, kg).unwrap();
        p.impulse(5, Vec3::X * 4.0, Vec3::ZERO);
        for _ in 0..180 {
            p.tiles(&h, 1.0 / 60.0);
            p.mire(1.0 / 60.0, |_| give);
            p.step(1.0 / 60.0, |_, q, _| at = q);
        }
        (at.y, at.x)
    }
    #[test]
    fn the_heavy_sinks_deeper_and_nothing_slides_far() {
        let firm = slide(400.0, Give::default());
        let heavy = slide(400.0, Give { soil: 0.1, snow: 0.0 });
        let light = slide(25.0, Give { soil: 0.1, snow: 0.0 });
        let snow = slide(400.0, Give { soil: 0.0, snow: 0.3 });
        assert!((firm.0 - 0.5).abs() < 0.02 && (snow.0 - 0.5).abs() < 0.02, "{firm:?} {snow:?}");
        assert!((heavy.0 - 0.4).abs() < 0.03 && (light.0 - 0.475).abs() < 0.02, "{heavy:?} {light:?}");
        assert!(heavy.1 < firm.1 * 0.9 && snow.1 < firm.1 * 0.9, "{firm:?} {heavy:?} {snow:?}");
    }
}
