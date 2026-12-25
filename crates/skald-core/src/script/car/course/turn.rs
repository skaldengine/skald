use crate::{cars::Vehicle, phys::Sight, scene::ColliderDesc, world::World};
use glam::{Quat, Vec3};
use skald_drive::Pedals;

const FROM: f32 = 60.0;
const TO: f32 = 35.0;
const SLOW: f32 = 2.4;
const LEGS: [f32; 2] = [18.0, 5.0];
const MOST: (u32, f32) = (14, 30.0);

pub(super) struct Turn {
    side: f32,
    way: f32,
    legs: u32,
    gone: f32,
    wait: f32,
    push: f32,
    secs: f32,
    pub failed: bool,
}
enum Way {
    Free,
    Shut,
    Somebody,
}

fn aside(v: &Vehicle, corners: &[Vec3]) -> f32 {
    let at = v.car.origin();
    let far = |q: &&Vec3| (**q - at).with_y(0.0).length() > 6.0;
    let Some(to) = corners.iter().find(far).or(corners.last()) else { return 0.0 };
    let d = v.car.s.rot.inverse() * (*to - at);
    d.x.atan2(-d.z).to_degrees()
}
fn stop(speed: f32) -> Pedals {
    let p = Pedals { pilot: true, ..Default::default() };
    match speed {
        ..-0.4 => Pedals { throttle: 0.6, ..p },
        0.4.. => Pedals { brake: 0.6, ..p },
        _ => Pedals { hand: 1.0, ..p },
    }
}

impl Turn {
    pub fn new(v: &Vehicle, corners: &[Vec3]) -> Option<Self> {
        let a = aside(v, corners);
        let side = if a < 0.0 { -1.0 } else { 1.0 };
        let all = Self { side, way: 1.0, legs: 0, gone: 0.0, wait: 0.0, push: 0.0, secs: 0.0, failed: false };
        (a.abs() > FROM).then_some(all)
    }
    pub fn step(
        &mut self,
        w: &World,
        id: u32,
        corners: &[Vec3],
        net: Option<usize>,
        mind: &[u32],
        dt: f32,
    ) -> Option<Pedals> {
        let v = w.car(id)?;
        let speed = v.car.speed();
        if self.failed {
            return Some(stop(speed));
        }
        if aside(v, corners).abs() < TO {
            if speed > -0.5 {
                return None;
            }
            return Some(stop(speed));
        }
        let roll = speed * self.way;
        self.secs += dt;
        self.gone += roll.max(0.0) * dt;
        let reach = 0.5 + roll.max(0.0) * 0.25 + roll.max(0.0).powi(2) / 7.0;
        let (turn, on) = match self.look(w, id, v, reach, net, mind) {
            Way::Free => (self.gone > LEGS[usize::from(self.way < 0.0)], true),
            Way::Shut => (roll < 0.3, false),
            Way::Somebody => {
                self.wait += dt;
                (self.wait > 2.0, false)
            }
        };
        if turn {
            self.legs += 1;
            (self.way, self.gone, self.wait, self.push) = (-self.way, 0.0, 0.0, 0.0);
            self.failed = self.legs > MOST.0 || self.secs > MOST.1;
        }
        if turn || !on {
            return Some(stop(speed));
        }
        self.wait = 0.0;
        self.push = if roll.abs() < 0.4 { (self.push + dt * 0.12).min(0.5) } else { (self.push - dt * 0.2).max(0.0) };
        let gas = (0.22 + (SLOW - roll) * 0.16 + self.push).clamp(0.0, 0.85);
        let (throttle, brake) = if self.way > 0.0 { (gas, 0.0) } else { (0.0, gas) };
        Some(Pedals { throttle, brake, steer: self.side * self.way, pilot: true, ..Default::default() })
    }
    fn look(&self, w: &World, id: u32, v: &Vehicle, reach: f32, net: Option<usize>, mind: &[u32]) -> Way {
        let (at, rot) = (v.car.origin(), v.car.s.rot);
        let [long, wide, _] = v.make.desc.size;
        for e in mind.iter().filter_map(|id| w.get(*id)) {
            let d = rot.inverse() * (e.pos - at);
            let far = -d.z * self.way;
            if d.x.abs() < wide * 0.5 + 0.5 && d.y.abs() < 2.0 && far > 0.0 && far < long * 0.5 + reach + 0.6 {
                return Way::Somebody;
            }
        }
        let swing = if self.way > 0.0 { Quat::from_rotation_y(-self.side * 0.35) } else { Quat::IDENTITY };
        let dir = rot * swing * Vec3::new(0.0, 0.0, -self.way);
        let nose = at + rot * Vec3::new(0.0, 0.6, -self.way * (long * 0.5 - 0.25));
        let bumper = ColliderDesc { shape: "box".into(), size: vec![wide * 0.5 + 0.1, 0.2, 0.2], ..Default::default() };
        let s = Sight { ignore: id, ..Default::default() };
        let hit = w.phys.cast(&bumper, nose, rot, dir, reach + 0.1, &s).ok().flatten();
        if hit.is_some_and(|h| h.normal.y.abs() < 0.7) {
            return Way::Shut;
        }
        let p = nose + dir * (reach + 0.4);
        if w.below(p.x, p.z, p.y + 0.5).y < p.y - 1.6 {
            return Way::Shut;
        }
        let off = |p: Vec3| {
            let n = net.and_then(|k| w.ai.nav.as_ref()?.nets.get(k));
            n.is_some_and(|n| n.mesh.nearest(p, n.desc.radius + 0.4, 2.0).is_none())
        };
        if off(p) && !off(at) { Way::Shut } else { Way::Free }
    }
}
