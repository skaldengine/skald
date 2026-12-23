//! Wieder aufstehen: aus jeder Lage in die Bewegung vom Rücken oder vom Bauch hineinblenden.
use super::Fate;
use crate::{
    anim::{FWD, get_up},
    world::{Event, Stir, World},
};
use glam::{Quat, Vec3};

/// So lange dauert es, bis die Bewegung allein gilt
const BLEND: f32 = 0.7;

impl World {
    /// Aufstehen. `false`, solange sie noch fällt oder etwas auf ihr liegt.
    pub fn get_up(&mut self, id: u32) -> bool {
        let Some(i) = self.index(id) else { return false };
        let e = &self.entities[i];
        let Some(c) = e.char.as_ref().filter(|c| c.is_down() && c.anim.rig.free.is_none()) else { return false };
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
        d.limbs.clear();
        self.events.push(Event::Stir(Stir::Rise { who: id }));
        true
    }
    /// Beim Aufstehen: von der Lage am Boden in die Bewegung übergehen
    pub(super) fn rise_on(&mut self, i: usize) {
        let dt = self.dt;
        let c = self.entities[i].char.as_mut().unwrap();
        let d = c.doll.as_mut().unwrap();
        d.time += dt;
        let k = (d.time / BLEND).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let anim = c.anim.global.clone();
        let mut parts: Vec<(usize, Quat, Vec3)> = vec![];
        for p in &d.plan.parts {
            let (b0, b1) = (d.base[p.bone], anim[p.bone]);
            parts.push(match p.parent {
                None => (p.bone, b0.0.slerp(b1.0, k), b0.1.lerp(b1.1, k)),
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
