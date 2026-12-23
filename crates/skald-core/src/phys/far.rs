//! Fernes ruht: Was weit weg von jeder Kamera noch fällt oder schwingt, bleibt stehen, wo es ist, und macht mit demselben
//! Schwung weiter, sobald jemand kommt. Nur mit `far` in `[physics]`.
use super::{Phys, V, g};
use glam::Vec3;
use rapier3d::prelude::*;

/// Erst wer um diesen Teil näher ist, weckt es wieder. Sonst hielte und löste es an der Grenze jedes Bild
const BACK: f32 = 0.9;

/// Schwung und eigene Sperren eines Körpers, der wartet
pub(super) struct Still {
    vel: V,
    spin: V,
    axes: LockedAxes,
}
impl Phys {
    /// Vor dem Rechenschritt. `off` sagt, wie weit die nächste Kamera von einem Ort ist, `more` sind lose Klumpen
    pub fn rest_far(&mut self, far: f32, off: impl Fn(Vec3) -> f32, more: impl Iterator<Item = RigidBodyHandle>) {
        let Self { w, bodies, still, carts, .. } = self;
        still.retain(|k, s| {
            let Some(b) = w.bodies.get_mut(RigidBodyHandle::from_raw_parts(k.0, k.1)) else { return false };
            let stay = off(g(b.translation())) > far * BACK;
            if stay {
                if b.linvel() != V::ZERO || b.angvel() != V::ZERO {
                    b.set_linvel(V::ZERO, false);
                    b.set_angvel(V::ZERO, false);
                }
            } else {
                s.free(b);
            }
            stay
        });
        // Wagen fahren weiter, sie haben ein Ziel
        let loose = bodies.values().copied().filter(|h| !carts.iter().any(|c| c.ctl.chassis == *h));
        for h in loose.chain(more) {
            let Some(b) = w.bodies.get(h) else { continue };
            let key = h.into_raw_parts();
            if b.is_sleeping() || !b.is_dynamic() || off(g(b.translation())) <= far || still.contains_key(&key) {
                continue;
            }
            let Some(b) = w.bodies.get_mut(h) else { continue };
            still.insert(key, Still { vel: b.linvel(), spin: b.angvel(), axes: b.locked_axes() });
            b.set_locked_axes(LockedAxes::all(), false);
            b.set_linvel(V::ZERO, false);
            b.set_angvel(V::ZERO, false);
        }
    }
    /// Niemand wartet mehr: Ab jetzt rechnen alle dasselbe, egal, wohin sie sehen
    pub fn wake_far(&mut self) {
        for (k, s) in std::mem::take(&mut self.still) {
            if let Some(b) = self.w.bodies.get_mut(RigidBodyHandle::from_raw_parts(k.0, k.1)) {
                s.free(b);
            }
        }
    }
    /// Jemand stößt genau diesen Körper an
    pub(super) fn free_far(&mut self, h: RigidBodyHandle) {
        if !self.still.is_empty()
            && let Some(s) = self.still.remove(&h.into_raw_parts())
            && let Some(b) = self.w.bodies.get_mut(h)
        {
            s.free(b);
        }
    }
    /// Womit dieser Körper weitermacht, falls er wartet
    pub(super) fn paused(&self, h: RigidBodyHandle) -> Option<(Vec3, Vec3)> {
        self.still.get(&h.into_raw_parts()).map(|s| (g(s.vel), g(s.spin)))
    }
    /// So viele warten gerade
    pub fn waiting(&self) -> usize {
        self.still.len()
    }
}
impl Still {
    pub fn free(&self, b: &mut RigidBody) {
        b.set_locked_axes(self.axes, true);
        b.set_linvel(self.vel, true);
        b.set_angvel(self.spin, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    use glam::Quat;

    #[test]
    fn who_waits_and_is_set_down_elsewhere_starts_at_rest() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
        p.dynamic(3, &d, "", Vec3::Y * 50.0, Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        for k in 0..40 {
            p.rest_far(30.0, |_| if k < 30 { 5.0 } else { 40.0 }, std::iter::empty());
            p.step(1.0 / 60.0, |_, _, _| {});
        }
        assert!(p.waiting() == 1 && p.motion(3).unwrap().0.y < -3.0);
        p.put(3, Vec3::Y * 20.0, Quat::IDENTITY, false);
        assert!(p.waiting() == 0 && p.motion(3).unwrap().0 == Vec3::ZERO);
    }
    #[test]
    fn a_falling_thing_waits_until_someone_comes() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
        p.dynamic(3, &d, "", Vec3::Y * 50.0, Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        let mut y = 50.0;
        let mut run = |p: &mut Phys, n: usize, away: f32| {
            for _ in 0..n {
                p.rest_far(30.0, |_| away, std::iter::empty());
                p.step(1.0 / 60.0, |_, q, _| y = q.y);
            }
            y
        };
        let a = run(&mut p, 30, 5.0);
        let speed = p.motion(3).unwrap().0.y;
        assert!(a < 49.5 && speed < -3.0);
        let b = run(&mut p, 200, 40.0);
        assert!((a - b).abs() < 1e-3, "it fell on from {a} to {b}");
        assert_eq!(p.waiting(), 1);
        // Knapp innerhalb der Grenze genügt noch nicht
        assert_eq!(run(&mut p, 5, 29.0), b);
        let c = run(&mut p, 1, 5.0);
        assert!(p.waiting() == 0 && p.motion(3).unwrap().0.y < speed && c < b);
    }
    #[test]
    fn a_push_frees_it_at_once() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
        p.dynamic(3, &d, "", Vec3::Y * 50.0, Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        p.rest_far(30.0, |_| 99.0, std::iter::empty());
        p.impulse(3, Vec3::X * 4.0, Vec3::ZERO);
        assert!(p.waiting() == 0 && p.motion(3).unwrap().0.x > 3.9);
    }
}
