use super::{float::Water, g, hull::Hull};
use rapier3d::prelude::RigidBody;

const LOOK_AGAIN: u32 = 16;
const FAR: f32 = 4.0;

pub(super) fn near(b: &RigidBody, water: &Water) -> bool {
    let p = g(b.translation());
    water(p).is_some_and(|w| w.y >= p.y - FAR)
}

pub(super) fn waits(b: &RigidBody, hull: Option<&Hull>, turn: u32) -> bool {
    b.is_sleeping() && hull.is_none_or(|h| h.dry) && !turn.is_multiple_of(LOOK_AGAIN)
}

pub(super) fn idle(b: &RigidBody, hull: &mut Hull, water: &Water) -> bool {
    hull.dry = false;
    if hull.fresh || hull.boat.is_some() {
        return false;
    }
    let p = g(b.translation());
    let now = water(p).map(|w| (w.y, w.flow));
    if hull.lift == 0.0 && now.is_none_or(|w| w.0 < p.y - FAR) {
        hull.dry = true;
        return true;
    }
    let same = match (now, hull.calm) {
        (Some(a), Some(b)) => {
            let level = (a.0 - b.0).abs() < 1e-3 || hull.is_deep(a.0 - p.y);
            level && a.1.distance_squared(b.1) < 1e-4
        }
        (None, None) => true,
        _ => false,
    };
    if b.is_sleeping() && same {
        return true;
    }
    hull.calm = now;
    false
}

impl Hull {
    fn is_deep(&self, above: f32) -> bool {
        let reach = self.cells.iter().map(|c| c.length_squared()).fold(0.0, f32::max).sqrt();
        above > self.own.max(0.0) + self.half + reach * 1.5 + 0.1 && self.under.iter().all(|u| *u >= 1.0)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        basin::Surface,
        phys::{Phys, Wake, g},
        scene::ColliderDesc,
        tally,
    };
    use glam::{Quat, Vec3};

    const DT: f32 = 1.0 / 60.0;

    fn stones(n: u32, mass: f32) -> Phys {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "box".into(), size: vec![0.3; 3], ..Default::default() };
        for k in 0..n {
            p.dynamic(k + 1, &d, "", Vec3::X * k as f32 * 3.0, Quat::IDENTITY, Vec3::ONE, mass).unwrap();
        }
        p
    }
    fn float(p: &mut Phys, steps: usize, y: Option<f32>, flow: f32) -> usize {
        let wave = |k: usize| 0.018 * (k as f32 * DT * 1.3).sin();
        tally::count("asked for water", || {
            for k in 0..steps {
                let surface = |y: f32| Surface { y: y + wave(k), depth: 99.0, flow: Vec3::X * flow, normal: Vec3::Y };
                p.float(DT, &|_| y.map(surface), &mut Wake::default());
            }
        })
    }
    fn asleep(p: &Phys) -> usize {
        p.w.bodies.iter().filter(|b| b.1.is_sleeping()).count()
    }

    #[test]
    fn who_sleeps_on_dry_land_seldom_asks_for_water_and_wakes_when_it_comes() {
        let mut p = stones(100, 20.0);
        p.w.bodies.iter_mut().for_each(|b| b.1.sleep());
        assert_eq!(float(&mut p, 64, None, 0.0), 400);
        assert_eq!(asleep(&p), 100);
        float(&mut p, 16, Some(3.0), 0.0);
        assert_eq!(asleep(&p), 0);
    }

    #[test]
    fn what_sleeps_deep_under_water_asks_once_per_step_until_a_current_comes() {
        let mut p = stones(10, 900.0);
        float(&mut p, 3, Some(8.0), 0.0);
        p.w.bodies.iter_mut().for_each(|b| b.1.sleep());
        assert_eq!(float(&mut p, 60, Some(8.0), 0.0), 600);
        assert_eq!(asleep(&p), 10);
        float(&mut p, 2, Some(8.0), 1.5);
        assert_eq!(asleep(&p), 0);
        assert!(p.w.bodies.iter().all(|b| g(b.1.linvel()).x > 0.0));
    }

    #[test]
    fn going_back_also_turns_back_who_asks_next() {
        let mut p = stones(40, 20.0);
        p.w.bodies.iter_mut().for_each(|b| b.1.sleep());
        float(&mut p, 5, None, 0.0);
        let kept = p.keep();
        let first = float(&mut p, 7, None, 0.0);
        p.go_back(&kept);
        assert_eq!(float(&mut p, 7, None, 0.0), first);
        assert!(first > 0 && first < 40, "{first}");
    }
}
