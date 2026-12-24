//! Figuren, deren Weg das Netz bestimmt: die eigene, die für jede Eingabe einzeln ein Stück geht, und fremde, die dorthin
//! gestellt werden, wo sie beim Server waren. Beide nehmen danach im gewöhnlichen Schritt nur noch ihre Haltung ein.
use super::{crowd::Others, pose::Job};
use crate::{
    phys::Moved,
    world::{CHAR, World},
};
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
    /// Figuren, die reiten oder keine Beine haben, gehen nicht je Eingabe, sondern einmal je Bild. Wer klettern kann, auch,
    /// außer das Skript lenkt sie in `net.move`
    fn strides(&self, id: u32) -> Option<usize> {
        let i = self.index(id)?;
        let e = &self.entities[i];
        let c = e.char.as_ref()?;
        let steered = c.travel.as_ref().is_none_or(|t| t.strides || t.heard);
        let free = steered && c.mount.is_none() && e.rope.is_none() && c.anim.rig.free.is_none();
        free.then_some(i)
    }
    /// Eine Figur um `dt` weitergehen lassen, ohne Haltung. `false`: Das geht gerade nicht, etwa beim Reiten. `again`: Sie
    /// ging diese Eingabe schon einmal
    pub(crate) fn drive(&mut self, id: u32, dt: f32, again: bool) -> bool {
        let Some(i) = self.strides(id) else { return false };
        let follows = self.others.follows();
        let e = &mut self.entities[i];
        let Some(c) = &mut e.char else { return false };
        if let Some(t) = &mut c.travel {
            t.strides = true;
        }
        let hangs = c.travel.as_ref().is_some_and(|t| t.attached());
        if c.marks.far != 0 && follows || c.frozen && hangs {
            // Sie bleibt, wo der Server sie zeigt. Eingefroren am Halt wartet auch die Schwerkraft
            c.led = Some(Led { real: Vec3::ZERO, clips: !c.frozen, near: true });
            return true;
        }
        let late = again || c.led.is_some();
        let (from, frozen) = (e.pos, c.frozen);
        let near = |k: &usize| self.entities[*k].pos.distance_squared(from) < 144.0;
        let near: Vec<usize> = self.entities.places(CHAR).filter(near).collect();
        let others = Others::new(&self.entities, &near);
        let was = std::mem::replace(&mut self.dt, dt);
        let root = self.clip_time(i, if frozen { 0.0 } else { dt });
        let held = if frozen { None } else { self.travel(i, late) };
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if let Some(h) = held {
            c.led = Some(Led { real: c.vel, clips: false, near: true });
            c.marks.held = Some(Box::new(h));
            self.dt = was;
            return true;
        }
        c.marks.held = None;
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
        let Self { entities, phys, .. } = self;
        let Some(c) = &mut entities[i].char else { return };
        // Gelenkt wurde sie vielleicht in `tick`: Dann geht sie einmal je Bild
        if c.travel.as_ref().is_some_and(|t| !t.strides) {
            return;
        }
        if let Some(t) = c.travel.as_mut().filter(|t| t.attached()) {
            // Was sie trägt, fährt weiter. Mit der nächsten Eingabe holt sie es ein
            if let Some(m) = phys.moved_of(t.mode.on()) {
                t.owed = Some(t.owed.map_or(m, |o| Moved::of(m.id, o.from, m.to)));
            }
        }
        c.led = Some(Led { real: c.vel, clips: false, near: true });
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
    /// Der Rest des Schritts für eine geführte Figur. Zurück kommt, was ihre Haltung danach wissen muss. Wer sich festhält,
    /// hat sie dann schon
    pub(super) fn follow_lead(&mut self, i: usize, l: Led, look: Option<Vec3>, wind: Vec3) -> Option<Job> {
        let dt = self.dt;
        if l.clips {
            let e = &self.entities[i];
            let (pos, yaw) = (e.pos, e.char.as_ref().unwrap().yaw);
            self.clip_time(i, dt);
            let e = &mut self.entities[i];
            (e.pos, e.char.as_mut().unwrap().yaw) = (pos, yaw);
        }
        self.wade(i, l.real);
        let c = self.entities[i].char.as_ref().unwrap();
        if c.travel.as_ref().is_some_and(|t| t.attached()) {
            if let Some(h) = c.marks.held.clone() {
                self.stay(i, &h, look, wind);
            }
            return None;
        }
        Some(Job { i, near: l.near, real: l.real, look })
    }
}
