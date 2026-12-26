use crate::world::{CHAR, Entity, Event, FallDesc, Stir, World, end_in};
use glam::Vec3;
use std::collections::BTreeSet;

const TOLD: usize = 32;
const LEAP: f32 = 2.0;

impl World {
    pub(super) fn push_matter(&mut self) {
        self.wake_ties();
        let Self { phys, entities, .. } = self;
        phys.pull_pegs(LEAP, |e| end_in(entities, e));
        phys.pull_flesh(|e| end_in(entities, e));
        self.ram();
        let lame = |e: &Entity| e.char.as_ref().is_some_and(|c| !c.slack.is_empty());
        if self.phys.lively() || self.entities.of(CHAR).any(lame) {
            self.brace();
            self.pull_dolls();
            self.pull_yard();
            self.rest_far();
            self.fly();
        }
    }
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
    fn brace(&mut self) {
        let dt = self.dt.max(1e-3);
        let Self { phys, entities, events, .. } = self;
        let (mut keep, mut fell) = (BTreeSet::new(), vec![]);
        for e in entities.of(CHAR) {
            let Some(c) = e.char.as_ref().filter(|c| e.stands() && c.anim.rig.free.is_none() && !e.is_off()) else {
                continue;
            };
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
            let _ = self.fall(id, &FallDesc { impulse: Some(j), at: Some(at), ..Default::default() });
        }
    }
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
