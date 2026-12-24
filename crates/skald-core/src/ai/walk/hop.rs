//! Verbindungen, die niemand geht: hinunterspringen, über Lücken, auf Kanten, Leitern. Das Skript erfährt davon und
//! kann die passende Animation spielen.
use super::{Mover, Phase, Walk, flat, steer::yaw_of};
use crate::{
    ai::Nav,
    world::{Event, World},
};
use glam::Vec3;
use skald_nav::{Jump, JumpKind};

const GRAVITY: f32 = 19.0;

#[derive(Clone)]
pub struct Flight {
    jump: Jump,
    /// Stück des Wegs, das dahinter weitergeht
    leg: usize,
    t: f32,
    secs: f32,
    from: Vec3,
}
impl Flight {
    pub fn new(jump: Jump, leg: usize) -> Self {
        Self { jump, leg, t: -1.0, secs: 0.0, from: Vec3::ZERO }
    }
    fn secs(&self) -> f32 {
        let (d, up) = (flat(self.jump.to - self.from).length(), self.jump.to.y - self.from.y);
        match self.jump.kind {
            JumpKind::Climb => 0.7 + up.max(0.0) * 0.55,
            JumpKind::Ladder => 0.4 + up.abs() / 1.3,
            // Oben am höchsten Punkt 0,35 m über der höheren Kante
            _ => {
                let rise = up.max(0.0) + 0.35;
                let t = (2.0 * rise / GRAVITY).sqrt() + (2.0 * (rise - up) / GRAVITY).sqrt();
                t.max(d / 7.0)
            }
        }
    }
    /// Ort nach dem Anteil `k` der Zeit
    fn at(&self, k: f32) -> Vec3 {
        let (a, b) = (self.from, self.jump.to);
        let ease = |k: f32| k * k * (3.0 - 2.0 * k);
        match self.jump.kind {
            JumpKind::Climb | JumpKind::Ladder => {
                // Erst hoch, dann hinüber. Abwärts umgekehrt
                let (up, over) = if b.y > a.y { (k / 0.78, (k - 0.72) / 0.28) } else { ((k - 0.2) / 0.8, k / 0.25) };
                let y = a.y + (b.y - a.y) * up.clamp(0.0, 1.0);
                a.lerp(b, ease(over.clamp(0.0, 1.0))).with_y(y)
            }
            _ => {
                let vy = (b.y - a.y) / self.secs + 0.5 * GRAVITY * self.secs;
                let t = k * self.secs;
                a.lerp(b, k).with_y(a.y + vy * t - 0.5 * GRAVITY * t * t)
            }
        }
    }
}
impl Walk {
    /// Ein Bild in der Luft oder an der Leiter
    pub(super) fn fly(&mut self, m: &mut Mover, id: u32, nav: &Nav, w: &mut World) {
        let dt = w.dt;
        let Some(f) = &mut m.hop else { return };
        let Some(e) = w.get_mut(id) else { return };
        let c = e.char.as_mut().unwrap();
        let mut told = None;
        if f.t < 0.0 {
            (f.t, f.from) = (0.0, e.pos);
            f.secs = f.secs();
            (c.solid, c.sinks) = (false, true);
            let name = f.jump.kind.name().to_string();
            told = Some(Event::Note { kind: "hop", who: id, by: 0, pos: f.jump.to, name, value: f.secs });
        }
        f.t += dt;
        let k = (f.t / f.secs).min(1.0);
        let to = f.at(k);
        let way = flat(f.jump.to - f.from);
        if way.length() > 0.1 {
            let d = (yaw_of(way) - c.yaw + 180.0).rem_euclid(360.0) - 180.0;
            c.yaw += d.clamp(-540.0 * dt, 540.0 * dt);
        }
        c.vel = if dt > 0.0 { (to - e.pos) / dt } else { Vec3::ZERO }.with_y(0.0);
        (c.want, c.vy, c.grounded) = (Vec3::ZERO, 0.0, k >= 1.0);
        e.pos = to;
        c.stance.last = to;
        if k >= 1.0 {
            (c.solid, c.sinks) = (true, false);
            let next = f.leg + 1;
            m.vel = flat(c.vel).clamp_length_max(m.order.speed);
            (m.leg, m.hop, m.phase) = (next, None, Phase::Going);
            m.spot = nav.spot(m.net, to);
        }
        w.events.extend(told);
    }
}
