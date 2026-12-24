//! Rumpf: liegt auf der Ebene durch alle Füße, federt, wiegt sich im Takt, biegt sich in Kurven und im Galopp.
use super::{Beast, desc::Kind, plan::Plan, pose::BeastPose};
use crate::{
    anim::{
        animator::Frame,
        math::{damp, mix, smooth, spring, swing_out, wrap},
    },
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// Lage des Rumpfs in diesem Bild
#[derive(Clone, Copy, Debug, Default)]
pub struct Trunk {
    /// Grundrichtung ohne Wiegen und Biegen
    pub q: Quat,
    /// Mitte zwischen den Beinreihen in Hüfthöhe
    pub mid: Vec3,
    /// Biegung zur Seite von hinten nach vorne, Grad
    pub bend: f32,
}
/// Was der Rumpf sich von Bild zu Bild merkt
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pub yaw: f32,
    pub pos: Vec3,
    vel: Vec3,
    /// Grad je Sekunde, geglättet
    pub spin: f32,
    /// Meter je Sekunde senkrecht
    pub rise: f32,
    /// Höhe über dem Standort, Neigung, Rollen: je Wert und Tempo
    height: [f32; 2],
    pitch: [f32; 2],
    roll: [f32; 2],
    /// Einfedern nach einer Landung
    drop: [f32; 2],
    /// Schwingen im Takt: vorne, hinten je (Höhe, drehen, rollen)
    sway: [Vec3; 2],
    flex: f32,
    bend: f32,
    lean: f32,
    /// Beschleunigung nach vorne
    pub pull: f32,
    /// So viel tiefer stehen Vor- und Hinterhand, weil sonst ein Bein zu kurz wäre
    low: [f32; 2],
    hurt: Vec3,
    hurt_v: Vec3,
}
impl Motion {
    pub fn hit(&mut self, dir: Vec3) {
        self.hurt_v += dir;
    }
    pub fn shift(&mut self, by: Vec3) {
        self.pos += by;
    }
    /// Drehung und Beschleunigung aus dem Unterschied zum letzten Bild
    pub fn notice(&mut self, f: &Frame, fresh: bool) {
        let dt = f.dt.max(1e-3);
        if fresh {
            *self = Self { yaw: f.i.yaw, pos: f.i.pos, vel: f.i.vel, ..Self::default() };
        }
        let spin = (wrap(f.i.yaw - self.yaw) / dt).clamp(-400.0, 400.0);
        self.spin += (spin - self.spin) * damp(9.0, f.dt);
        self.rise = (f.i.pos.y - self.pos.y) / dt;
        let pull = -(f.ry.inverse() * (f.i.vel - self.vel)).z / dt;
        self.pull += (pull.clamp(-14.0, 14.0) - self.pull) * damp(6.0, f.dt);
        (self.yaw, self.pos, self.vel) = (f.i.yaw, f.i.pos, f.i.vel);
        swing_out(&mut self.hurt, &mut self.hurt_v, 13.0, 0.58, f.dt);
    }
    /// Eine Plattform dreht das Tier mit: das zählt nicht als eigene Drehung
    pub fn ride(&mut self, turn: f32, at: Vec3) {
        self.yaw += turn;
        self.pos = at;
    }
}
fn toward(x: &mut [f32; 2], to: f32, rate: f32, dt: f32) {
    let mut off = x[0] - to;
    spring(&mut off, &mut x[1], rate, dt);
    x[0] = to + off;
}

/// Ausgleichsebene durch die Höhe aller Füße: Mitte, Steigung nach vorne, Steigung nach rechts
fn slope(b: &Beast, p: &Plan, y: f32) -> Vec3 {
    let n = p.legs.len() as f32;
    let mid = p.middle();
    let mean = b.feet.iter().map(|x| x.level - y).sum::<f32>() / n;
    let (mut zz, mut zy, mut xx, mut xy) = (1e-4, 0.0, 1e-4, 0.0);
    for (x, l) in b.feet.iter().zip(&p.legs) {
        let (z, side, up) = (mid.z - l.home.z, l.home.x, x.level - y - mean);
        zz += z * z;
        zy += z * up;
        xx += side * side;
        xy += side * up;
    }
    Vec3::new(mean, zy / zz, if p.legs.len() > 2 { xy / xx } else { 0.0 })
}

impl Beast {
    /// Lage des Bodens unter den Füßen: Neigung nach vorne und nach rechts, Bogenmaß, und Höhe über `y` dort, wo das
    /// Tier steht
    pub(in crate::anim) fn slope(&self, p: &Plan, y: f32, scale: f32) -> Vec3 {
        if self.feet.len() != p.legs.len() || p.rows < 2 {
            return Vec3::ZERO;
        }
        let v = slope(self, p, y);
        let up = (v.x + v.y * p.middle().z).clamp(-0.4 * p.h * scale, 0.4 * p.h * scale);
        Vec3::new((v.y / scale).atan().clamp(-0.6, 0.6), (v.z / scale).atan().clamp(-0.35, 0.35), up)
    }
    /// Rumpf einrichten und seine Knochen legen. `pose`: was Animationen dazutun
    pub(super) fn trunk(
        &mut self,
        f: &Frame,
        p: &Plan,
        pose: &BeastPose,
        air: bool,
        global: &mut [(Quat, Vec3)],
    ) -> Trunk {
        let (s, h, dt) = (f.i.scale, p.h * f.i.scale, f.dt);
        let speed = f.i.vel.length();
        let fit = slope(self, p, f.i.pos.y);
        let run = self.beat.run;
        let m = &mut self.motion;
        let (up, pitch, roll) = if self.swims {
            // Vorn etwas höher als hinten, sonst käme Wasser in die Nase
            (0.0, 6.0 + m.rise.clamp(-1.5, 1.5) * 4.0, 0.0)
        } else if air {
            (0.0, m.rise.atan2(speed.max(2.0)).to_degrees() * 0.6, 0.0)
        } else {
            let most = 0.55 * h;
            (fit.x.clamp(-most, most), (fit.y / s).atan().to_degrees(), (fit.z / s).atan().to_degrees() * 0.65)
        };
        toward(&mut m.height, up, 15.0, dt);
        toward(&mut m.pitch, pitch.clamp(-48.0, 48.0), if air { 7.0 } else { 10.0 }, dt);
        toward(&mut m.roll, roll.clamp(-28.0, 28.0), 9.0, dt);
        if self.fresh {
            (m.height, m.pitch, m.roll) = ([up, 0.0], [pitch, 0.0], [roll, 0.0]);
        }
        let [mut x, mut v] = m.drop.map(|a| Vec3::Y * a);
        swing_out(&mut x, &mut v, 12.2, 0.7, dt);
        m.drop = [x.y.clamp(-0.35 * h, 0.1 * h), v.y];

        self.sway(p, f, air);
        let m = &mut self.motion;
        // In der Kurve neigt es sich hinein, der Rücken folgt dem Bogen
        let round = (speed * m.spin.to_radians() / 9.81).atan().to_degrees();
        // Im Flug trägt nur die Schräglage durch den Bogen
        let round = match (self.flies, self.swims) {
            (true, _) => round.clamp(-60.0, 60.0) * 0.95,
            (_, true) => 0.0,
            _ => round.clamp(-32.0, 32.0) * 0.62,
        };
        m.lean += (round - m.lean) * damp(if self.flies { 2.5 } else { 5.0 }, dt);
        let arc = m.spin.to_radians() / speed.max(1.2 * h.sqrt()) * p.span() * s;
        let most = 26.0 * p.flex.clamp(0.4, 1.5);
        m.bend += ((arc.to_degrees() * 0.5).clamp(-most, most) - m.bend) * damp(6.0, dt);

        let ends = [pose.chest * h + Vec3::Y * m.sway[0].x, pose.hips * h + Vec3::Y * m.sway[1].x];
        let hurt = f.ry.inverse() * m.hurt;
        let squat = if self.swims { 0.0 } else { (m.pull * 0.55).clamp(-6.0, 5.0) };
        let turn = quat_deg([0.0, m.pitch[0] + squat + hurt.z * 14.0, m.roll[0] + m.lean - hurt.x * 26.0]);
        let lift = m.height[0] + m.drop[0] - h * (0.025 * run + 0.03 * self.beat.bound);
        let place = |low: [f32; 2]| {
            let e = [ends[0] - Vec3::Y * low[0], ends[1] - Vec3::Y * low[1]];
            let gap = (e[0] - e[1]) / (p.span() * s).max(1e-3);
            let q = f.ry * quat_deg([-gap.x.atan().to_degrees(), gap.y.atan().to_degrees(), 0.0]) * turn;
            let side = Vec3::new(hurt.x * 0.05, 0.0, hurt.z * 0.05) * p.h;
            let shift = pose.shift * h + (e[0] + e[1]) * 0.5 + Vec3::Y * lift;
            let mid = f.i.pos + f.ry * (p.middle() * s + shift + side);
            Trunk { q: q * quat_deg(pose.turn.into()), mid, bend: 0.0 }
        };
        // Vor- und Hinterhand sinken, bis jedes stehende Bein reicht, und kommen langsam wieder hoch
        let mut low = self.motion.low.map(|l| l * (1.0 - damp(9.0, dt)));
        let bend = self.motion.bend;
        for _ in 0..if air || pose.loose > 0.5 { 1 } else { 4 } {
            let t = Trunk { bend, ..place(low) };
            self.lay(f, p, &t, pose, global);
            let more = self.missing(f, p, &t, pose, global);
            if more[0].max(more[1]) < 1e-4 * h {
                break;
            }
            low = [0, 1].map(|k| (low[k] + more[k] * 1.03).min(mix(0.5, 0.3, run) * h));
        }
        if air || pose.loose > 0.5 {
            low = self.motion.low.map(|l| l * (1.0 - damp(9.0, dt)));
        }
        self.motion.low = low;
        let t = Trunk { bend, ..place(low) };
        self.lay(f, p, &t, pose, global);
        t
    }

    /// Auf und ab, Drehen und Kippen von Vor- und Hinterhand, abgelesen an den Beinen selbst
    fn sway(&mut self, p: &Plan, f: &Frame, air: bool) {
        let (h, run, bound) = (p.h * f.i.scale, self.beat.run, self.beat.bound);
        let on = if self.beat.goes && !air { 1.0 } else { 0.0 };
        let mut ahead = [0.0f32; 2];
        for (end, ahead) in ahead.iter_mut().enumerate() {
            let (mut load, mut n, mut twist, mut tilt) = (0.0, 0.0f32, 0.0, 0.0);
            for (x, l) in self.feet.iter().zip(&p.legs) {
                if p.rows > 1 && (p.place(l.home.z) < 0.0) as usize != end {
                    continue;
                }
                let side = if l.right { 1.0 } else { -1.0 };
                n += 1.0;
                load += x.load;
                *ahead += x.ahead;
                twist += x.ahead * side;
                tilt += x.load * side;
            }
            *ahead /= n.max(1.0);
            let mean = self.beat.duty * 2.0 / PI;
            let amp = mix(0.018, mix(-0.045, -0.075, bound), run) * if p.legs.len() > 4 { 0.3 } else { 1.0 };
            let yaw = mix(5.5, 3.0, run) * (1.0 - bound * 0.6) * if end == 0 { 0.6 } else { 1.0 };
            let up = (load / n.max(1.0) - mean) * amp * h * 2.0;
            let want = Vec3::new(up, twist * yaw, tilt * mix(2.6, 1.6, run));
            let s = &mut self.motion.sway[end];
            *s = s.lerp(want * on, damp(26.0, f.dt));
        }
        // Gestreckt oder gesammelt: Hinterbeine vor, Vorderbeine zurück krümmt den Rücken
        let soft = match p.kind {
            Kind::Cat => 17.0,
            Kind::Horse => 3.5,
            Kind::Dog => 14.0,
            _ => 0.0,
        };
        let stretch = if air { -0.35 * (self.motion.rise * 1.5).clamp(-1.0, 1.0) } else { ahead[1] - ahead[0] };
        let want = stretch.clamp(-1.2, 1.2) * soft * p.flex * if air { 0.8 } else { bound };
        self.motion.flex += (want - self.motion.flex) * damp(18.0, f.dt);
    }

    /// Wie weit Vor- und Hinterhand tiefer müssen, damit jedes stehende Bein bis zum Boden reicht
    fn missing(&self, f: &Frame, p: &Plan, t: &Trunk, pose: &BeastPose, global: &[(Quat, Vec3)]) -> [f32; 2] {
        let (mut low, s) = ([0.0f32; 2], f.i.scale);
        for (k, (x, l)) in self.feet.iter().zip(&p.legs).enumerate() {
            // Ein Fuß kurz vor dem Aufsetzen zählt schon mit, damit der Leib nicht erst dann fällt
            let (joint, w) = x.air.map_or_else(
                || (self.sole(k, f, p, t, pose).0, 1.0),
                |a| {
                    let at = a.to - f.i.vel * a.left.max(0.0) + Vec3::Y * (self.ankle[k] * s);
                    (at, smooth((a.q * 2.0 - 1.0).clamp(0.0, 1.0)))
                },
            );
            let d = joint - self.hip(k, f, p, global).1;
            let long = l.reach * s;
            let high = (long * long - d.x * d.x - d.z * d.z).max(long * long * 0.2).sqrt();
            let end = (p.place(l.home.z) < 0.0) as usize;
            low[end] = low[end].max((-d.y - high) * w);
        }
        low
    }

    /// Knochen der Wirbelsäule auf den Rumpf legen
    fn lay(&self, f: &Frame, p: &Plan, t: &Trunk, pose: &BeastPose, global: &mut [(Quat, Vec3)]) {
        let (s, m, bind) = (f.i.scale, &self.motion, &f.rig.bind);
        let turned = |x: f32| {
            let w = x + 0.5;
            let own = m.sway[1].lerp(m.sway[0], w);
            let clip = pose.hips_rot * (1.0 - w) + pose.chest_rot * w;
            quat_deg([t.bend * 2.0 * x + own.y + clip.x, -m.flex * 2.0 * x + clip.y, own.z + clip.z])
        };
        let mut at = Vec3::ZERO;
        for (k, b) in p.spine.iter().enumerate() {
            let q = t.q * turned(p.along[k]);
            if k > 0 {
                // Jeder Wirbel hängt an seinem Elternknochen, der auch der vordere sein kann
                let last = p.spine[k - 1];
                let hold = if f.rig.parent[*b] == last as i32 { global[last].0 } else { q };
                at += hold * ((bind[*b] - bind[last]) * s);
            }
            global[*b] = (q, at);
        }
        let (a, z) = (p.spine[0], *p.spine.last().unwrap());
        let rest = (bind[a] + bind[z]) * 0.5 - p.middle();
        let off = t.mid + t.q * (rest * s) - (global[a].1 + global[z].1) * 0.5;
        p.spine.iter().for_each(|b| global[*b].1 += off);
    }
    /// Aufprall einer Landung mit `v` m/s
    pub fn land(&mut self, v: f32) {
        self.motion.drop[1] += v.clamp(-9.0, 0.0) * 0.42;
    }
}
