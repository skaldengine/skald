//! Ein Bild der losen Welt: Figuren stemmen sich dagegen, Räume und Gelenke ziehen, danach klingt, was aufprallt.
use crate::world::{CHAR, Entity, Event, FallDesc, Stir, World, end_in};
use glam::Vec3;
use std::collections::BTreeSet;

/// So viele Aufpralle erfährt ein Skript höchstens je Bild
const TOLD: usize = 32;
/// Woran etwas hängt, das springt nicht weiter in einem Bild, m. Darüber wurde es versetzt
const LEAP: f32 = 2.0;

impl World {
    /// Vor dem Rechenschritt: alles, was von außen auf lose Körper wirkt
    pub(super) fn push_matter(&mut self) {
        let Self { phys, entities, .. } = self;
        phys.pull_pegs(LEAP, |e| end_in(entities, e));
        phys.pull_flesh(|e| end_in(entities, e));
        self.ram();
        // Ein schlaffes Glied braucht seinen Körper auch dort, wo sonst nichts lose ist
        let lame = |e: &Entity| e.char.as_ref().is_some_and(|c| !c.slack.is_empty());
        if self.phys.lively() || self.entities.of(CHAR).any(lame) {
            self.brace();
            self.pull_dolls();
            self.pull_yard();
            self.rest_far();
            self.fly();
        }
    }
    /// Loses weit weg von jeder Kamera wartet, wenn die Szene es erlaubt. Nicht, wo mehrere dasselbe Spiel rechnen: Dort
    /// darf nichts davon abhängen, wohin jemand sieht
    fn rest_far(&mut self) {
        let far = self.scene.physics.far;
        if far <= 0.0 || self.base.is_some() || self.blind {
            self.phys.wake_far();
            return;
        }
        let mut eyes = vec![self.cam.pos];
        eyes.extend(self.panes.more.iter().map(|m| m.0.pos));
        let off = |p: Vec3| eyes.iter().map(|e| e.distance(p)).fold(f32::MAX, f32::min);
        self.phys.rest_far(far, off, self.wrecks.bodies());
    }
    /// Figuren gegen lose Teile: wegstoßen, schieben, belasten, getroffen werden
    fn brace(&mut self) {
        let dt = self.dt.max(1e-3);
        let Self { phys, entities, events, tree, .. } = self;
        let (mut keep, mut fell) = (BTreeSet::new(), vec![]);
        for e in entities.of(CHAR) {
            let Some(c) = e.char.as_ref().filter(|c| e.stands() && c.anim.rig.free.is_none() && tree.is_active(e.id))
            else {
                continue;
            };
            // Wer in einem Auto sitzt, den schützt es
            if c.mount.is_some_and(|m| m.chair.is_some()) {
                continue;
            }
            let s = e.scale.x;
            let weight = c.desc.weight * s.powi(3);
            let vel = (e.pos - e.prev.w_axis.truncate()) / dt;
            let mut b = c.build(e.id, s);
            keep.insert(e.id);
            phys.body_of(&b, e.pos, vel.length() > 25.0);
            b.foot = b.foot.min(0.2 * s);
            if c.grounded && c.want.length() > 0.2 {
                phys.heave(&b, e.pos, c.want, c.desc.push * s * s, dt);
            }
            if c.grounded && c.stance.on != 0 {
                phys.burden(c.stance.on, e.pos, phys.rules.gravity * weight * dt);
            }
            let hit = phys.bump(&b, e.pos, Vec3::new(vel.x, 0.0, vel.z), weight);
            if let Some(h) = hit.filter(|h| h.by != c.stance.on) {
                let (by, pos, dir, speed, impulse) = (h.by, h.pos, h.dir, h.speed, h.impulse);
                events.push(Event::Stir(Stir::Bump { who: e.id, by, pos, dir, speed, impulse }));
                let knock = c.desc.ragdoll.knock;
                if knock > 0.0 && impulse / weight > knock {
                    fell.push((e.id, dir * impulse, pos));
                }
            }
        }
        phys.keep_bodies(&keep);
        for (id, j, at) in fell {
            // Nur Figuren stehen in der Liste, das geht nie schief
            let _ = self.fall(id, &FallDesc { impulse: Some(j), at: Some(at), ..Default::default() });
        }
    }
    /// Nach dem Rechenschritt: Gelenke reißen, Aufpralle klingen, Räume melden
    pub(super) fn hear_matter(&mut self) {
        self.read_dolls();
        self.read_flesh();
        for (id, name, pos) in self.phys.strain() {
            self.events.push(Event::Stir(Stir::Snap { name, id, pos }));
        }
        let touches = self.phys.touches().to_vec();
        self.sound_yard(&touches);
        self.feel_wrecks(&touches);
        self.read_wrecks();
        self.bear_wrecks();
        self.tend_stand();
        for t in touches.iter().take(TOLD) {
            let kinds = [t.a.kind, t.b.kind].map(|k| self.phys.rules.kind_name(k).to_string());
            let (a, b, pos, normal, speed, impulse) = (t.a.id, t.b.id, t.pos, t.normal, t.speed, t.impulse);
            let bodies = [a, b].map(|id| self.phys.core(id));
            self.events.push(Event::Stir(Stir::Touch { a, b, bodies, kinds, pos, normal, speed, impulse }));
        }
    }
}
