//! Ein Bild eines Tiers: von den Animationsebenen bis zu den Knochen für die Karte.
use super::{
    Beast,
    feet::{self, Drive},
    paddle::paddle,
    plan::Plan,
    pose::BeastPose,
};
use crate::anim::{
    animator::{Animator, Frame},
    math::{damp, smooth},
    skin::skin_bone,
};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

impl Animator {
    /// Haltung aller Ebenen. Zweite Zahl: wie stark Animationen den ganzen Körper führen
    fn blend_beast(&mut self) -> (BeastPose, f32) {
        let mut pose = self.base.sample_beast(self.time);
        self.fade_base(|b, time, w| pose = pose.lerp(&b.sample_beast(time), w));
        let mut full = 0.0f32;
        for (clip, t, w) in self.playing() {
            pose = pose.lerp(&clip.sample_beast(t), smooth(w));
            full = full.max(if clip.upper { 0.0 } else { smooth(w) });
        }
        (pose, full)
    }

    pub(in crate::anim) fn solve_beast(&mut self, f: &Frame, p: &Plan) {
        self.age_base(f.dt);
        let (pose, full) = self.blend_beast();
        let b = &mut self.beast;
        (b.time, b.fresh) = (self.time, self.fresh);
        if b.fresh || b.feet.len() != p.legs.len() {
            b.begin(f, p);
        }
        b.swims = f.i.afloat > 0.5 && !f.i.airborne;
        let falling = b.motion.rise;
        b.motion.notice(f, b.fresh);
        let air = f.i.airborne && !b.fresh;
        if b.air && !air {
            b.land(falling);
        }
        (b.air, b.flies) = (air, air && f.i.flies);
        // Auch wer sich auf der Stelle dreht, läuft: gemessen wird am äußersten Fuß
        let around = b.motion.spin.to_radians().abs() * p.span() * 0.5;
        let speed = f.i.vel.length() / f.i.scale + around;
        b.speed = speed;
        let slow = f.i.scale.max(0.05).sqrt();
        match (air, b.swims) {
            (true, _) => b.beat.step(p, 0.0, 0.0, f.i.scale, f.dt),
            // Im Wasser rudern die Beine im Takt eines langsamen Trabs, auch auf der Stelle
            (_, true) => b.beat.step(p, p.paces[0] * 1.15 * slow, 0.0, f.i.scale, f.dt * 0.7),
            _ => b.beat.step(p, speed, b.motion.spin, f.i.scale, f.dt),
        }
        b.breathe(p, f.dt);
        if air {
            let tilt = f.ry * Quat::from_rotation_x((b.motion.rise * 5.0).clamp(-35.0, 35.0).to_radians());
            // Im Flug bleiben die Beine angezogen, bis es zur Landung sinkt
            let low = if b.flies { 0.35 + b.wings.open * 0.5 } else { 0.0 };
            feet::hang(&mut b.feet, p, f, tilt, ((b.motion.rise + 2.5) / 5.0).clamp(low, 1.0));
        } else if b.swims {
            paddle(&mut b.feet, p, f, &b.beat, (speed / (0.8 * p.h.sqrt())).clamp(0.45, 1.0));
        } else {
            let quiet = full * pose.exact.max(pose.loose) > 0.5;
            let drive = Drive { vel: f.i.vel, spin: b.motion.spin, quiet };
            feet::walk(&mut b.feet, p, f, &b.beat, drive, &mut self.falls);
        }
        let t = b.trunk(f, p, &pose, air || b.swims, &mut self.global);
        for k in 0..p.legs.len() {
            b.feet[k].short = b.leg(k, f, p, &t, &pose, &mut self.global);
            b.feet[k].posed = pose.loose > 1e-3 || pose.foot(p, k).length_squared() > 1e-6;
        }
        b.head(f, p, &t, &pose, &mut self.global);
        b.strands(f, p, &pose, &mut self.global);
        if let Some(w) = &p.wings {
            b.spread(f, p, w, &mut self.global);
        }
        self.hang_rest(f);
        // Im Maul: dort hängen Beute und Stöckchen
        let (q, at) = self.global[p.jaw.or(p.head).unwrap_or(p.ribs)];
        self.weapon = [Mat4::from_rotation_translation(q, at); 2];
        self.fresh = false;
        self.write_skin(f.i.scale);
        // Der Brustkorb wird beim Atmen weiter
        let b = &self.beast;
        let deep = 0.012 + 0.020 * b.effort;
        let wide = f.i.scale * (1.0 + deep * (0.5 - 0.5 * (b.breath * TAU).cos()));
        let (q, at) = self.global[p.ribs];
        self.skin[p.ribs] = skin_bone(q, at, f.rig.bind[p.ribs], wide);
    }
}
impl Beast {
    /// Erstes Bild oder nach einem Ortswechsel: hinstellen
    fn begin(&mut self, f: &Frame, p: &Plan) {
        self.ankle = p.legs.iter().map(|l| f.rig.bind[l.foot].y).collect();
        self.nr = (f.i.pos.x * 1.37 + f.i.pos.z * 2.11).rem_euclid(1.0) * 40.0;
        (self.breath, self.look) = (self.nr.fract(), Vec3::ZERO);
        feet::plant(&mut self.feet, p, f);
    }
    fn breathe(&mut self, p: &Plan, dt: f32) {
        let want = self.beat.run * 0.7 + self.beat.bound * 0.3;
        // Außer Atem kommt man schnell, zu Atem langsam
        self.effort += (want - self.effort) * damp(if want > self.effort { 0.25 } else { 0.09 }, dt);
        let calm = 0.32 / p.h.max(0.05).powf(0.3);
        // Im Galopp atmet ein Tier im Takt seiner Sprünge
        let rate = calm + self.effort * (1.0 / self.beat.cycle - calm).max(1.0);
        self.breath = (self.breath + rate * dt).fract();
    }
}
