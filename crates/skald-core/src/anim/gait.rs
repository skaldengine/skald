//! Der Gang: Schrittlänge und Takt aus der Geschwindigkeit, dadurch rutschen die Füße nicht. Dazu wiegt der Körper.
use super::{
    animator::{Animator, Frame},
    math::{damp, mix, smooth},
    pose::Pose,
};
use crate::scene::quat_deg;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Der Gang in diesem Bild
pub(super) struct Gait {
    /// Richtung in Figurachsen und Tempo je Körpergröße
    pub dir: Vec3,
    speed: f32,
    /// 0 = Gehen, 1 = Rennen
    pub run: f32,
    /// Dauer eines Doppelschritts in Sekunden und der Anteil, den ein Fuß am Boden ist
    cycle: f32,
    duty: f32,
    /// Wie stark der Gang die Haltung bestimmt, 0..1
    pub w: f32,
    phase: f32,
    old_phase: f32,
}
/// Wo ein Fuß in seinem Schritt gerade ist
pub(super) struct Swing {
    /// Ort entlang der Laufrichtung, Anteil der Schrittlänge
    pub along: f32,
    pub lift: f32,
    pub pitch: f32,
    /// Setzt in diesem Bild auf
    pub lands: bool,
    /// In der Luft: Anteil des Schwungs und Sekunden, bis er aufsetzt
    pub air: f32,
    pub left: f32,
}

impl Animator {
    /// Takt weiterdrehen. `full`: wie stark eine Animation die Beine führt.
    pub(super) fn step_gait(&mut self, f: &Frame, full: f32) -> Gait {
        let lv = f.ry.inverse() * f.i.vel;
        let sp = Vec3::new(lv.x, 0.0, lv.z).length() / f.u;
        let goes = if sp > 0.25 && !f.i.airborne { 1.0 } else { 0.0 };
        if self.air && !f.i.airborne {
            // Aus dem Flug sofort in den Lauf, die Füße gleiten hinein
            (self.walk, self.gait, self.lands) = (goes, lv / f.u, 0.3);
        }
        self.lands -= f.dt;
        let full = if self.lands > 0.0 { 0.0 } else { full };
        self.walk += (goes * (1.0 - full) - self.walk).clamp(-f.dt * 6.0, f.dt * 6.0);
        self.gait = self.gait.lerp(lv / f.u, damp(12.0, f.dt));
        let speed = self.gait.length().max(0.01);
        let run = ((speed - 2.4) / 2.2).clamp(0.0, 1.0);
        let cycle = mix(1.12 / (0.55 + 0.32 * speed).max(0.6), 0.70 / (0.72 + 0.055 * speed), run);
        // Auf Treppen werden die Schritte kürzer, sonst hängt die Hüfte zwischen drei Stufen
        let cycle = cycle * (1.0 - 0.55 * self.steepness(f).min(0.6));
        let cycle = cycle / (1.0 + self.life.even());
        let old_phase = self.phase;
        if self.walk > 0.0 {
            self.phase = (self.phase + f.dt / cycle).fract();
        }
        Gait {
            dir: self.gait / speed,
            speed,
            run,
            cycle,
            duty: mix(0.62, 0.36, run),
            w: self.walk,
            phase: self.phase,
            old_phase,
        }
    }
}
impl Gait {
    /// Meter, die ein Fuß am Boden zurückbleibt, bei Größe 1
    pub fn stride(&self) -> f32 {
        self.speed * self.cycle * self.duty
    }
    /// Auf und ab, Gewicht über dem Standbein, Gegendrehung von Hüfte und Brust, pendelnde Arme
    pub fn sway(&self, pose: &mut Pose, act: f32) {
        let (w, run) = (self.w, self.run);
        if w <= 0.0 {
            return;
        }
        let ph = self.phase * TAU;
        let up = 1.0 - act;
        let fw = -self.dir.z;
        pose.hips.y += w
            * (mix(-0.030, -0.075, run)
                + mix(0.018, 0.038, run) * -(2.0 * ph).cos() * if run > 0.5 { -1.0 } else { 1.0 });
        pose.hips.x += w * mix(0.022, 0.008, run) * ph.sin();
        let sw = w * mix(6.0, 10.0, run) * ph.cos();
        pose.hips_r = pose.hips_r * quat_deg([sw * fw, 0.0, w * 2.0 * ph.sin()]);
        pose.spine = quat_deg([-sw * fw * 1.2, 0.0, 0.0]) * pose.spine;
        pose.chest = quat_deg([-sw * fw * 0.8 * up, 0.0, 0.0]) * pose.chest;
        let tilt = mix(2.0, 13.0, run) * w;
        pose.hips_r = quat_deg([0.0, -tilt * fw, -tilt * 0.6 * self.dir.x]) * pose.hips_r;
        for (k, s) in [(0, 1.0f32), (1, -1.0)] {
            let a = ph.cos() * s * w * up * if k == 0 { 1.0 - pose.two } else { 0.35 + 0.65 * (1.0 - pose.two) };
            pose.hand[k].z += a * mix(0.10, 0.24, run) * fw;
            pose.hand[k].y += w * up * (mix(0.01, 0.10, run) - a.abs() * 0.03);
        }
    }
    /// Lage des linken (0) oder rechten (1) Fußes im Schritt
    pub fn swing(&self, foot: usize) -> Swing {
        let half = if foot == 0 { 0.0 } else { 0.5 };
        let (p, old) = ((self.phase + half).fract(), (self.old_phase + half).fract());
        let lands = old > p;
        if p < self.duty {
            let q = p / self.duty;
            let pitch = mix(18.0, 0.0, (q * 5.0).min(1.0)) - ((q - 0.62) / 0.38).max(0.0).powi(2) * 44.0;
            return Swing { along: 0.5 - q, lift: 0.0, pitch, lands, air: 0.0, left: 0.0 };
        }
        let q = (p - self.duty) / (1.0 - self.duty);
        let c = smooth(q);
        Swing {
            along: c - 0.5,
            lift: (q * PI).sin().powf(0.8) * mix(0.085, 0.24, self.run) * (1.0 + 0.6 * (1.0 - q) * self.run),
            pitch: mix(-44.0, 18.0, c) - self.run * 24.0 * (q * PI).sin(),
            lands,
            air: q,
            left: (1.0 - q) * (1.0 - self.duty) * self.cycle,
        }
    }
}
