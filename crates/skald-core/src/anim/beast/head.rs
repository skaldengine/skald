//! Hals, Kopf, Kiefer und Ohren.
use super::{Beast, desc::Kind, plan::Plan, pose::BeastPose, trunk::Trunk};
use crate::{
    anim::{
        animator::Frame,
        math::{damp, mix},
    },
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Zufall aus einer Zahl, damit dieselbe Aufnahme dieselben Ohren zucken lässt
fn dice(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43758.547).fract().abs()
}

impl Beast {
    pub(super) fn head(&mut self, f: &Frame, p: &Plan, t: &Trunk, pose: &BeastPose, global: &mut [(Quat, Vec3)]) {
        let Some(head) = p.head else { return };
        let bind = &f.rig.bind;
        let chest = *p.spine.last().unwrap();
        self.turn_look(f, t, if self.fresh { t.mid } else { global[head].1 });
        self.nod(f, p);
        let calm = 1.0 - pose.loose;
        // Schwimmend streckt es den Kopf über das Wasser
        let high = if p.kind == Kind::Horse { 5.0 } else { 24.0 };
        self.crane += (if self.swims { high } else { 0.0 } - self.crane) * damp(4.0, f.dt);
        let lift = (mix(p.carry[0], p.carry[1], self.beat.run) + self.bob + self.crane) * calm;
        let look = self.look * calm;
        let bend = t.bend * 0.9;
        let count = p.neck.len().max(1) as f32;
        let mut last = (global[chest].0, global[chest].1, chest);
        for (k, b) in p.neck.iter().enumerate() {
            let w = (k + 1) as f32 / count;
            let turn = [
                (bend + look.x * 0.55 + pose.neck.x) * w,
                (lift + look.y * 0.45 + pose.neck.y) * w,
                (pose.neck.z - look.x * 0.12) * w,
            ];
            let at = last.1 + last.0 * ((bind[*b] - bind[last.2]) * f.i.scale);
            last = (global[chest].0 * quat_deg(turn), at, *b);
            global[*b] = (last.0, last.1);
        }
        // Der Kopf hält sich gegen das Schwingen des Rumpfs ruhig
        let level = t.q.slerp(f.ry * quat_deg(pose.turn.into()), 0.35 * calm);
        let clip = quat_deg((pose.neck + pose.chest_rot).into());
        let own = quat_deg([look.x * 0.45 + pose.head.x, look.y * 0.55 + pose.head.y, pose.head.z]);
        let q = level * quat_deg([bend + look.x * 0.55, look.y * 0.45, 0.0]) * clip * own;
        global[head] = (q, last.1 + last.0 * ((bind[head] - bind[last.2]) * f.i.scale));
        self.face(f, p, pose, head, global);
    }
    /// Nicken: Trägt das Vorderbein, geht der Kopf hoch
    fn nod(&mut self, f: &Frame, p: &Plan) {
        let deep = match p.kind {
            Kind::Horse => mix(5.5, 3.0, self.beat.run) + self.beat.bound * 5.0,
            Kind::Bird => 9.0,
            _ => 2.0,
        };
        let (mut load, mut n) = (0.0, 0.0f32);
        for (x, _) in self.feet.iter().zip(&p.legs).filter(|(_, l)| l.row == 0) {
            (load, n) = (load + x.load, n + 1.0);
        }
        let want = (load / n.max(1.0) - self.beat.duty * 2.0 / PI) * deep * 2.4;
        self.bob += (if self.beat.goes { want } else { 0.0 } - self.bob) * damp(14.0, f.dt);
    }
    /// Blickziel vom Rumpf aus: der Hals übernimmt gut die Hälfte
    fn turn_look(&mut self, f: &Frame, t: &Trunk, eye: Vec3) {
        let want = f.i.look.map_or(Vec3::ZERO, |at| {
            let d = t.q.inverse() * (at - eye);
            let yaw = (-d.x).atan2(-d.z).to_degrees();
            let up = d.y.atan2(Vec3::new(d.x, 0.0, d.z).length().max(0.1)).to_degrees();
            // Hinter sich blickt kein Tier: dort lässt es nach
            let w = ((165.0 - yaw.abs()) / 45.0).clamp(0.0, 1.0);
            Vec3::new(yaw.clamp(-95.0, 95.0) * w, up.clamp(-48.0, 42.0) * w, 0.0)
        });
        self.look = self.look.lerp(want, damp(5.0, f.dt));
    }
    /// Kiefer und Ohren
    fn face(&mut self, f: &Frame, p: &Plan, pose: &BeastPose, head: usize, global: &mut [(Quat, Vec3)]) {
        let bind = &f.rig.bind;
        let (qh, ph) = global[head];
        let put = |b: usize, q: Quat| (qh * q, ph + qh * ((bind[b] - bind[head]) * f.i.scale));
        if let Some(j) = p.jaw {
            // Hunde und Wölfe hecheln nach dem Laufen
            let pant = if p.kind == Kind::Dog { ((self.effort - 0.25) * 1.3).clamp(0.0, 1.0) } else { 0.0 };
            let open = pose.jaw + pant * (13.0 + 3.0 * (self.breath * TAU).sin()) * (1.0 - pose.loose);
            global[j] = put(j, quat_deg([0.0, -open, 0.0]));
        }
        let mood = pose.ears - self.beat.bound * 0.45;
        self.ears += (mood - self.ears) * damp(9.0, f.dt);
        for (k, e) in p.ears.iter().enumerate() {
            let side = (bind[*e].x - bind[head].x).signum();
            // Ab und zu zuckt ein Ohr oder dreht sich zu einem Geräusch
            let clock = self.time * 0.7 + k as f32 * 0.37 + self.nr;
            let (slot, within) = (clock.floor(), clock.fract());
            let on = dice(slot + k as f32 * 7.0 + self.nr) > 0.62;
            let kick = if on { (within * 9.0).min(1.0) * (1.0 - ((within - 0.35) * 4.0).clamp(0.0, 1.0)) } else { 0.0 };
            let kick = kick * (dice(slot * 1.7) * 2.0 - 0.7);
            let back = (-self.ears).max(0.0) * 62.0 - self.ears.max(0.0) * 9.0;
            let turn = side * (back * 0.35 - kick * 34.0);
            global[*e] = put(*e, quat_deg([turn, back, -side * back * 0.35]));
        }
    }
}
