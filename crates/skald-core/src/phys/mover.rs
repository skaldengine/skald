//! Beliebige Dinge durch die Welt schieben: Sie gleiten an Hindernissen entlang, steigen Stufen, haften am Boden, und
//! „unten“ darf überall sein. Damit läuft alles, was keine Figur mit Skelett ist: Kugel, Panzer, Raumschiff, Käfer an
//! der Decke, Held eines Spiels von der Seite.
use super::{Phys, g, layer::*, v};
use crate::assets::Height;
use glam::Vec3;
use rapier3d::{
    control::{CharacterAutostep, CharacterCollision, CharacterLength, KinematicCharacterController},
    prelude::*,
};
use serde::Deserialize;

/// Wie sich ein Ding bewegt
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SlideDesc {
    /// Wo oben ist
    pub up: Vec3,
    /// So hohe Stufen steigt es, m
    pub step: f32,
    /// Steiler als so viele Grad geht es nicht hinauf
    pub slope: f32,
    /// So weit unter ihm darf der Boden sein, damit es daran haften bleibt, m
    pub snap: f32,
    /// So stark schiebt es lose Dinge, N
    pub push: f32,
}
impl Default for SlideDesc {
    fn default() -> Self {
        Self { up: Vec3::Y, step: 0.0, slope: 50.0, snap: 0.1, push: 0.0 }
    }
}
/// Woran es unterwegs stieß
#[derive(Clone, Copy, Debug)]
pub struct Met {
    pub entity: u32,
    pub pos: Vec3,
    pub normal: Vec3,
}
#[derive(Clone, Debug, Default)]
pub struct Slid {
    /// Weg, der wirklich ging
    pub way: Vec3,
    pub grounded: bool,
    /// Rutscht etwas Steiles hinunter
    pub sliding: bool,
    pub met: Vec<Met>,
}

impl Phys {
    /// Das Ding `id` mit festem Körper um `way` bewegen. Es selbst bleibt stehen, zurück kommt der Weg, der frei ist.
    pub fn slide_thing(&mut self, id: u32, way: Vec3, d: &SlideDesc, h: Option<&Height>, dt: f32) -> Option<Slid> {
        let own = *self.fixed.get(&id)?;
        let c = self.w.colliders.get(own)?;
        let (shape, at) = (c.shared_shape().clone(), *c.position());
        if let Some(h) = h {
            let b = c.compute_aabb().loosened(super::sane::near(v(way), 90.0) + d.snap + 0.5);
            self.lay(h, g(b.mins), g(b.maxs));
        }
        let abs = CharacterLength::Absolute;
        let walk = KinematicCharacterController {
            up: v(d.up.normalize_or(Vec3::Y)),
            offset: abs(0.01),
            autostep: (d.step > 0.0).then_some(CharacterAutostep {
                max_height: abs(d.step),
                min_width: abs(0.05),
                include_dynamic_bodies: false,
            }),
            max_slope_climb_angle: d.slope.to_radians(),
            min_slope_slide_angle: d.slope.to_radians(),
            snap_to_ground: (d.snap > 0.0).then_some(abs(d.snap)),
            ..Default::default()
        };
        let mut f = QueryFilter::default().groups(group(FEEL, FIXED | FIRM | SOIL)).exclude_sensors();
        f.exclude_collider = Some(own);
        let mut met: Vec<CharacterCollision> = vec![];
        let q = self.w.query_pipeline_with_filter(f);
        let m = walk.move_shape(dt.max(1e-4), &q, &*shape, &at, v(way), |c| met.push(c));
        let out = met.iter().map(|m| Met {
            entity: self.w.colliders.get(m.handle).map_or(0, |c| c.user_data as u32),
            pos: g(m.hit.witness1),
            normal: g(m.hit.normal1),
        });
        let out =
            Slid { way: g(m.translation), grounded: m.grounded, sliding: m.is_sliding_down_slope, met: out.collect() };
        if d.push > 0.0 {
            self.shove_met(&met, way / dt.max(1e-4), d.push * dt);
        }
        Some(out)
    }
    /// Loses im Weg anschieben: höchstens `most` Ns, und nie schneller als das Ding selbst sein will
    fn shove_met(&mut self, met: &[CharacterCollision], vel: Vec3, most: f32) {
        let mut left = most;
        for m in met {
            let Some(b) = self.w.colliders.get(m.handle).and_then(|c| c.parent()) else { continue };
            let Some(b) = self.w.bodies.get_mut(b).filter(|b| b.is_dynamic()) else { continue };
            let (n, at) = (-g(m.hit.normal1), m.hit.witness1);
            let slow = (vel - g(b.velocity_at_point(at))).dot(n);
            let j = (slow * b.mass()).clamp(0.0, left);
            left -= j;
            b.apply_impulse_at_point(v(n * j), at, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{phys::tests::boxed, scene::ColliderDesc};
    use glam::Quat;
    fn world(at: Vec3) -> Phys {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
        boxed(&mut p, 2, Vec3::new(3.0, 0.1, 0.0), Vec3::new(1.0, 0.1, 5.0));
        boxed(&mut p, 3, Vec3::new(8.0, 1.0, 0.0), Vec3::new(0.5, 1.0, 5.0));
        let d = ColliderDesc { shape: "capsule".into(), size: vec![0.3, 0.4], ..Default::default() };
        p.fixed(9, &d, "", at, Quat::IDENTITY, Vec3::ONE).unwrap();
        p.step(0.016, |_, _, _| {});
        p
    }
    /// `n` Bilder lang mit `v` m/s, dazu Fallen in Richtung `-up`
    fn go(p: &mut Phys, mut at: Vec3, v: Vec3, d: &SlideDesc, n: usize) -> (Vec3, Slid) {
        let c = ColliderDesc { shape: "capsule".into(), size: vec![0.3, 0.4], ..Default::default() };
        let mut last = Slid::default();
        for _ in 0..n {
            last = p.slide_thing(9, (v - d.up * 2.0) / 60.0, d, None, 1.0 / 60.0).unwrap();
            at += last.way;
            p.place(9, &c, "", at, Quat::IDENTITY, Vec3::ONE);
        }
        (at, last)
    }
    #[test]
    fn it_climbs_a_step_and_stops_at_a_wall() {
        let d = SlideDesc { step: 0.3, ..Default::default() };
        let start = Vec3::new(0.0, 0.72, 0.0);
        let (at, s) = go(&mut world(start), start, Vec3::X * 3.0, &d, 60);
        assert!((at.y - 0.91).abs() < 0.03 && s.grounded, "{at}");
        let (at, s) = go(&mut world(start), start, Vec3::X * 4.0, &d, 240);
        assert!((7.1..7.25).contains(&at.x), "{at}");
        assert!(s.met.iter().any(|m| m.entity == 3 && m.normal.x < -0.9), "{s:?}");
        // Ohne `step` hält schon die Stufe auf
        let flat = SlideDesc::default();
        assert!(go(&mut world(start), start, Vec3::X * 3.0, &flat, 90).0.x < 2.0);
    }
    #[test]
    fn it_walks_on_a_wall_when_up_says_so() {
        let start = Vec3::new(7.18, 1.0, 0.0);
        let d = SlideDesc { up: Vec3::NEG_X, ..Default::default() };
        let (at, s) = go(&mut world(start), start, Vec3::Z * 2.0, &d, 60);
        assert!(s.grounded && (at.z - 2.0).abs() < 0.1 && (at.y - 1.0).abs() < 0.02, "{at} {s:?}");
    }
}
