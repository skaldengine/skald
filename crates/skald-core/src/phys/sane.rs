//! Werte, die keine Zahlen sind. Ein Skript teilt durch 0, und schon hat ein Körper keinen Ort mehr. Hier kommen sie
//! nicht hinein, und wer entwickelt, erfährt davon.
use super::{Phys, V};
use glam::{Quat, Vec3};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// So oft steht das höchstens im Protokoll, ein Skript macht denselben Fehler in jedem Bild
const TOLD: u32 = 12;
static SAID: AtomicU32 = AtomicU32::new(0);

/// Kleiner wird nichts, was eine Form hat: Ein Modell der Größe 0 hat keine Hülle und keine Seiten
const LEAST: f32 = 1e-3;

/// Sind das alles Zahlen? Sonst steht einmal da, was mit `id` nicht geschah
pub(super) fn sound(what: &str, id: u32, all: &[Vec3]) -> bool {
    let fine = all.iter().all(|a| a.is_finite());
    if !fine {
        tell(&format!("{what} entity #{id} was ignored because it is not a number"));
    }
    fine
}
pub(super) fn sound_turn(q: Quat) -> bool {
    q.is_finite() && q.length_squared() > 1e-12
}
/// Größe eines Dings, nie 0
pub(super) fn grown(scale: Vec3) -> Vec3 {
    Vec3::from_array(scale.to_array().map(|s| if s.abs() < LEAST { LEAST.copysign(s) } else { s }))
}
pub(crate) fn tell(what: &str) {
    if SAID.fetch_add(1, Relaxed) < TOLD {
        log::warn!("{what}. Look for a division by zero in the script");
    }
}

impl Phys {
    /// Was rapier im letzten Rechenschritt angehalten hat, weil sein Ort oder Tempo keine Zahl mehr war
    pub(super) fn report_lost(&self) {
        let q = self.w.quarantine();
        // Ist alles gesagt, kostet es auch nichts mehr
        if q.is_empty() || SAID.load(Relaxed) >= TOLD {
            return;
        }
        let bodies = q.bodies().iter().filter_map(|h| self.w.bodies.get(*h)).map(|b| b.user_data as u32);
        let shapes = q.colliders().iter().filter_map(|h| self.w.colliders.get(*h)).map(|c| c.user_data as u32);
        for id in bodies.chain(shapes) {
            tell(&format!("the body of entity #{id} stands still now, its position or speed is not a number"));
        }
        if !q.soft_bodies().is_empty() {
            tell("a soft body stands still now, its position or speed is not a number");
        }
    }
}
/// Reicht für alles, was in einem Bild geschieht. Schnelleres legt sonst Boden für ganze Länder an
pub(super) fn near(way: V, most: f32) -> f32 {
    let l = way.length();
    if l.is_finite() { l.min(most) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{phys::tests::boxed, scene::ColliderDesc};
    fn cube() -> ColliderDesc {
        ColliderDesc { shape: "box".into(), size: vec![0.2; 3], ..Default::default() }
    }
    #[test]
    fn what_is_not_a_number_changes_nothing() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::ZERO, Vec3::new(5.0, 0.5, 5.0));
        let up = Vec3::Y * 0.7;
        p.dynamic(2, &cube(), "", up, Quat::IDENTITY, Vec3::ONE, 5.0).unwrap();
        let bad = Vec3::new(f32::NAN, 0.0, 0.0);
        for _ in 0..30 {
            p.kick(2, bad, None);
            p.kick(2, Vec3::X, Some(bad));
            p.impulse(2, bad, Vec3::ZERO);
            p.impulse(2, Vec3::ZERO, Vec3::splat(f32::INFINITY));
            p.twist(2, bad);
            p.put(2, bad, Quat::IDENTITY, true);
            p.place(1, &cube(), "", bad, Quat::IDENTITY, Vec3::ONE);
            p.place(1, &cube(), "", Vec3::ZERO, Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), Vec3::ONE);
            p.step(1.0 / 60.0, |_, at, _| assert!(at.is_finite()));
        }
        let m = p.motion(2).unwrap();
        assert!(m.0.length() < 0.05, "{:?}", m.0);
        // Der feste Boden steht noch, wo er stand, und Strahlen finden ihn
        assert!((p.ray(Vec3::Y * 5.0 + Vec3::X * 3.0, Vec3::NEG_Y, 9.0, None).unwrap().dist - 4.5).abs() < 1e-3);
    }
    #[test]
    fn a_thing_of_size_zero_keeps_a_body() {
        let mut p = Phys::default();
        let c = |k: usize| Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2 & 1) as f32);
        let t: Vec<[Vec3; 3]> = (0..6).map(|k| [c(k), c(k + 1), c(k + 2)]).collect();
        p.add_hull("stein", &t).unwrap();
        p.add_mesh("stein", &t).unwrap();
        for (id, shape) in [(1, "hull"), (2, "mesh")] {
            let d = ColliderDesc { shape: shape.into(), size: vec![], ..Default::default() };
            p.fixed(id, &d, "stein", Vec3::ZERO, Quat::IDENTITY, Vec3::ONE).unwrap();
            p.place(id, &d, "stein", Vec3::X * 9.0, Quat::IDENTITY, Vec3::ZERO);
        }
        p.step(1.0 / 60.0, |_, _, _| {});
        // Beide sind umgezogen und winzig, wo sie waren, ist nichts mehr
        assert!(p.ray(Vec3::new(0.5, 5.0, 0.5), Vec3::NEG_Y, 9.0, None).is_none());
    }
    #[test]
    fn a_ray_without_a_direction_ends() {
        let p = Phys::default();
        let flat = crate::assets::Height::flat();
        for d in [Vec3::ZERO, Vec3::splat(f32::NAN)] {
            assert!(p.ray(Vec3::Y, d, f32::INFINITY, Some(flat)).is_none());
        }
        assert!(p.ray(Vec3::Y, Vec3::X, f32::INFINITY, Some(flat)).is_none());
    }
}
