//! Figuren, deren Weg das Netz bestimmt: die eigene, die für jede Eingabe einzeln ein Stück geht, und fremde, die dorthin
//! gestellt werden, wo sie beim Server waren. Beide nehmen danach im gewöhnlichen Schritt nur noch ihre Haltung ein.
use super::{crowd::Others, pose::Job};
use crate::world::{CHAR, World};
use glam::{Quat, Vec3};

/// Weg, den das Netz in diesem Bild schon festgelegt hat
#[derive(Clone, Copy, Debug)]
pub struct Led {
    /// Wirkliche Geschwindigkeit
    pub real: Vec3,
    /// Animationen laufen hier noch weiter
    pub clips: bool,
    /// Feste Körper in der Nähe
    pub near: bool,
}

impl World {
    /// Figuren, die klettern können, reiten oder keine Beine haben, gehen nicht je Eingabe, sondern einmal je Bild
    fn strides(&self, id: u32) -> Option<usize> {
        let i = self.index(id)?;
        let e = &self.entities[i];
        let c = e.char.as_ref()?;
        let free = c.travel.is_none() && c.mount.is_none() && e.rope.is_none() && c.anim.rig.free.is_none();
        free.then_some(i)
    }
    /// Eine Figur um `dt` weitergehen lassen, ohne Haltung. `false`: Das geht gerade nicht, etwa beim Klettern
    pub(crate) fn drive(&mut self, id: u32, dt: f32) -> bool {
        let Some(i) = self.strides(id) else { return false };
        let e = &self.entities[i];
        let Some(c) = &e.char else { return false };
        let (from, frozen) = (e.pos, c.frozen);
        let near = |k: &usize| self.entities[*k].pos.distance_squared(from) < 144.0;
        let near: Vec<usize> = self.entities.places(CHAR).filter(near).collect();
        let others = Others::new(&self.entities, &near);
        let was = std::mem::replace(&mut self.dt, dt);
        let root = self.clip_time(i, if frozen { 0.0 } else { dt });
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        c.reel = (c.reel - dt).max(0.0);
        c.vel = if frozen { Vec3::ZERO } else { c.vel + (c.wish() - c.vel).clamp_length_max(c.grip() * dt) };
        let mv = others.way(e, root, dt);
        let (near, _) = self.walk(i, mv);
        self.dt = was;
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        // Mehrere Eingaben in einem Bild: zusammen ein Weg
        let old = c.led.map_or(Vec3::ZERO, |l| l.real * was);
        c.led = Some(Led { real: (old + e.pos - from) / was.max(1e-4), clips: false, near });
        true
    }
    /// In diesem Bild keinen Schritt gehen: Die nächste Eingabe ihres Spielers ist noch unterwegs
    pub(crate) fn hold(&mut self, id: u32) {
        let Some(i) = self.strides(id) else { return };
        if let Some(c) = &mut self.entities[i].char {
            c.led = Some(Led { real: c.vel, clips: false, near: true });
        }
    }
    /// Eine fremde Figur hinstellen. `vel`: wie schnell sie sich beim Server bewegt, `over`: für so viele Sekunden ist
    /// ihr Weg nur vermutet
    pub(crate) fn lead(&mut self, id: u32, mut to: Vec3, yaw: f32, air: bool, vel: Vec3, over: f32) {
        let Some(i) = self.index(id) else { return };
        let pool = self.pool(i);
        let Self { entities, phys, height, dt, .. } = self;
        let e = &mut entities[i];
        let (s, from) = (e.scale.x, e.pos);
        let Some(c) = &mut e.char else { return };
        let mut foot = phys.footing(height.as_deref(), id);
        let r = Vec3::splat(c.desc.radius * s + 0.6 * s);
        // Wer fällt, landet spätestens auf dem Boden
        let fall = (-vel.y * over).max(0.0);
        foot = foot.within(to - r.with_y(c.step(s) * 2.0), to + r.with_y(c.desc.height * s + fall));
        let ground = foot.top(to.x, to.z, to.y + c.step(s) + fall, c.step(s) * 2.0 + fall);
        if fall > 0.0 {
            to.y = to.y.max(ground.y);
        }
        let stands = !air && (ground.y - to.y).abs() < c.step(s) + 0.1;
        (c.stance.on, c.stance.normal) = if stands { (ground.entity, ground.normal) } else { (0, Vec3::Y) };
        (c.stance.last, c.stance.rope, c.stance.stood) = (to, to, !air);
        // Wer im Wasser liegt oder Flügel hat und oben bleibt, verrät es durch seinen Ort
        c.stance.float = !air && pool.is_some_and(|p| ground.y < p.line - 0.05 && (to.y - p.line).abs() < 0.8 * s);
        c.stance.fly = air && c.anim.rig.beast.as_ref().is_some_and(|p| p.wings.is_some());
        (c.grounded, c.vy, c.yaw) = (!air, vel.y, yaw);
        (c.vel, c.want) = (vel.with_y(0.0), vel.with_y(0.0));
        let real = (to - from) / dt.max(1e-4);
        // Nach einem Sprung an einen anderen Ort rennt niemand
        let real = if real.length() > 40.0 { vel } else { real };
        c.led = Some(Led { real, clips: true, near: foot.near });
        (e.pos, e.rot) = (to, Quat::from_rotation_y(yaw.to_radians()));
    }
    /// Der Rest des Schritts für eine geführte Figur. Zurück kommt, was ihre Haltung danach wissen muss
    pub(super) fn follow_lead(&mut self, i: usize, l: Led, look: Option<Vec3>) -> Job {
        let dt = self.dt;
        if l.clips {
            let e = &self.entities[i];
            let (pos, yaw) = (e.pos, e.char.as_ref().unwrap().yaw);
            self.clip_time(i, dt);
            let e = &mut self.entities[i];
            (e.pos, e.char.as_mut().unwrap().yaw) = (pos, yaw);
        }
        self.wade(i, l.real);
        Job { i, near: l.near, real: l.real, look }
    }
}
