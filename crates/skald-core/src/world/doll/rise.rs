//! Wieder aufstehen: aus jeder Lage in die Bewegung vom Rücken oder vom Bauch hineinblenden.
use super::Fate;
use crate::{
    anim::{FWD, get_up},
    world::{Event, Stir, World},
};
use glam::{Quat, Vec3};

/// So lange dauert es, bis die Bewegung allein gilt
pub(super) const BLEND: f32 = 0.7;

impl World {
    /// Aufstehen. `false`, solange sie noch fällt oder etwas auf ihr liegt.
    pub fn get_up(&mut self, id: u32) -> bool {
        let Some(i) = self.index(id) else { return false };
        let e = &self.entities[i];
        let Some(c) = e.char.as_ref().filter(|c| c.is_down() && c.anim.rig.human()) else { return false };
        let d = c.doll.as_ref().unwrap();
        let root = d.plan.parts[0].bone;
        let (q, hips) = c.anim.global[root];
        let slow = self.phys.limb(d.limbs[0]).is_none_or(|m| m.vel.length() < 1.2);
        // Auf dem Rücken zeigt der Bauch nach oben, dann liegen die Füße vorne
        let back = (q * FWD).y > 0.0;
        let up = q * Vec3::Y;
        let flat = Vec3::new(up.x, 0.0, up.z);
        let face = if back { -flat } else { flat }.normalize_or(e.rot * FWD);
        let yaw = (-face.x).atan2(-face.z).to_degrees();
        let (scale, r) = (e.scale.x, &c.desc.ragdoll);
        let own = if back { &r.rise_back } else { &r.rise_front };
        let clip = c.clips.0.get(own).cloned().unwrap_or_else(|| get_up(back));
        let start = c.anim.hips_at_start(&clip) * scale;
        let mut at = hips - Quat::from_rotation_y(yaw.to_radians()) * start;
        at.y = self.phys.footing(self.height.as_deref(), id).top(at.x, at.z, hips.y + 0.4 * scale, 3.0).y;
        let mut b = c.build(id, scale);
        // Zum Aufstehen genügt gebückter Platz
        b.height *= 0.75;
        if !slow || !self.phys.fits(&b, at) {
            return false;
        }
        self.phys.drop_limbs(id);
        let e = &mut self.entities[i];
        (e.pos, e.rot) = (at, Quat::from_rotation_y(yaw.to_radians()));
        let c = e.char.as_mut().unwrap();
        (c.yaw, c.vel, c.want, c.vy, c.grounded) = (yaw, Vec3::ZERO, Vec3::ZERO, 0.0, true);
        c.stance = Default::default();
        (c.stance.last, c.stance.rope) = (at, at);
        let base = c.anim.global.clone();
        c.anim.reset();
        c.anim.play(clip, 0.0, 1.0, 0.0, false);
        let d = c.doll.as_mut().unwrap();
        (d.fate, d.base, d.time) = (Fate::Rising, base, 0.0);
        (d.blend, d.from) = (BLEND, at);
        d.limbs.clear();
        self.events.push(Event::Stir(Stir::Rise { who: id }));
        true
    }
    /// Aus jeder Lage in `secs` Sekunden zurück in die laufende Bewegung, auch mitten im Flug. Der Schwung bleibt, und
    /// steuern lässt sie sich sofort wieder.
    pub fn recover(&mut self, id: u32, secs: f32) {
        let Some(i) = self.index(id) else { return };
        let e = &mut self.entities[i];
        let Some(c) = e.char.as_mut() else { return };
        let Some(d) = c.doll.as_mut() else { return };
        match d.fate {
            Fate::Down => {}
            // Einzelne Glieder heilen von selbst weich aus
            Fate::Struck => return d.until.fill(0.0),
            Fate::Rising | Fate::Back => return,
        }
        let base = c.anim.global.clone();
        let q = base[d.plan.parts[0].bone].0;
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        // Wer liegt, schaut nicht nach vorne, sondern dorthin, wo beim Aufstehen vorne ist
        let (face, up) = (q * FWD, flat(q * Vec3::Y));
        let face = if flat(face).length() > 0.5 { flat(face) } else { up * -face.y.signum() };
        let face = face.normalize_or(e.rot * FWD);
        c.yaw = (-face.x).atan2(-face.z).to_degrees();
        e.rot = Quat::from_rotation_y(c.yaw.to_radians());
        c.vy = if c.grounded { 0.0 } else { c.vel.y };
        c.vel.y = 0.0;
        c.stance = Default::default();
        (c.stance.last, c.stance.rope) = (e.pos, e.pos);
        c.anim.reset();
        (d.fate, d.base, d.time) = (Fate::Back, base, 0.0);
        (d.blend, d.from) = (secs.max(0.05), e.pos);
        d.limbs.clear();
        self.phys.drop_limbs(id);
        self.events.push(Event::Stir(Stir::Rise { who: id }));
    }
    /// Beim Aufstehen: von der Lage am Boden in die Bewegung übergehen
    pub(super) fn rise_on(&mut self, i: usize) {
        let (dt, pos) = (self.dt, self.entities[i].pos);
        let c = self.entities[i].char.as_mut().unwrap();
        let d = c.doll.as_mut().unwrap();
        d.time += dt;
        // Die alte Haltung kommt mit, wohin die Figur inzwischen geht
        let go = pos - d.from;
        let k = (d.time / d.blend).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let anim = c.anim.global.clone();
        let mut parts: Vec<(usize, Quat, Vec3)> = vec![];
        for p in &d.plan.parts {
            let (b0, b1) = (d.base[p.bone], anim[p.bone]);
            parts.push(match p.parent {
                None => (p.bone, b0.0.slerp(b1.0, k), (b0.1 + go).lerp(b1.1, k)),
                Some(up) => {
                    let (bone, q, at) = parts[up];
                    let rel = |g: &[(Quat, Vec3)]| g[bone].0.inverse() * g[p.bone].0;
                    let off = |g: &[(Quat, Vec3)]| g[bone].0.inverse() * (g[p.bone].1 - g[bone].1);
                    let q1 = (q * rel(&d.base).slerp(rel(&anim), k)).normalize();
                    (p.bone, q1, at + q * off(&d.base).lerp(off(&anim), k))
                }
            });
        }
        self.wear(i, &parts, &anim);
        if k >= 1.0 {
            let c = self.entities[i].char.as_mut().unwrap();
            c.doll = None;
            c.anim.worn = false;
        }
    }
}
