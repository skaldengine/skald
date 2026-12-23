//! Blick: Die Augen springen in Sakkaden von Punkt zu Punkt und halten ihn fest, auch wenn sich der Kopf dreht.
//! Beide zielen einzeln, so entsteht das Schielen auf Nahes von selbst. Der Kopf kommt langsam nach.
use super::{See, Sum, desc::EyesDesc, near};
use crate::{anim::FWD, scene::Rng};
use glam::{Quat, Vec3};

/// Ohne Ziel liegt der Blick so weit weg, Meter
const FAR: f32 = 3.0;
/// Näher als so viele Meter schielt niemand
const CLOSE: f32 = 0.18;

#[derive(Clone)]
pub(super) struct Gaze {
    /// Jetzige Blickrichtung in der Welt
    dir: Vec3,
    far: f32,
    /// Laufende Sakkade: von, vergangene Zeit, Dauer
    jump: Option<(Vec3, f32, f32)>,
    /// So lange liegt das Ziel schon daneben
    late: f32,
    /// Neben dem Ziel: rechts und hoch in Grad, und wie lange noch
    aside: [f32; 2],
    hold: f32,
    /// Der Kopf wandert ohne Ziel mit, Grad
    head: [f32; 2],
    fresh: bool,
}

/// Ergebnis für ein Bild
pub(super) struct Now {
    pub eyes: [Quat; 2],
    /// Je Auge rechts und hoch, −1..1 der Grenze
    pub look: [[f32; 2]; 2],
    /// Zusätzlich für den Kopf: drehen, heben
    pub head: [f32; 2],
    /// Größe einer Sakkade, die gerade beginnt, Grad
    pub leap: f32,
}

/// Richtung um `a` = [rechts, hoch] Grad neben `d`
fn beside(d: Vec3, a: [f32; 2]) -> Vec3 {
    let right = d.cross(Vec3::Y).normalize_or(Vec3::X);
    Quat::from_axis_angle(Vec3::Y, -a[0].to_radians()) * (Quat::from_axis_angle(right, a[1].to_radians()) * d)
}

impl Gaze {
    pub fn new(rng: &mut Rng) -> Self {
        let hold = rng.range(0.3, 1.2);
        Self { dir: FWD, far: FAR, jump: None, late: 0.0, aside: [0.0; 2], hold, head: [0.0; 2], fresh: true }
    }

    pub fn step(&mut self, s: &See, e: &EyesDesc, sum: &Sum, busy: f32, talk: f32, rng: &mut Rng) -> Now {
        let mid = (s.eyes[0] + s.eyes[1]) * 0.5;
        let restless = busy * (1.0 + sum.restless).max(0.0);
        self.wander(s, restless, talk, rng);
        let aim = s.target.map(|t| t - mid).filter(|d| d.length() > 0.02);
        let off = [self.aside[0] + sum.gaze[0], self.aside[1] + sum.gaze[1]];
        // Hinter dem Rücken ist nichts zu sehen: dann schauen die Augen nur an die Grenze
        let want = beside(aim.unwrap_or(s.body * FWD).normalize_or(FWD), off);
        let far = aim.map_or(FAR, |d| d.length().max(CLOSE));
        self.far += (far - self.far) * near(if self.fresh { 1e3 } else { 14.0 }, s.dt);
        let leap = self.follow(want, s.dt, rng);
        let point = mid + self.dir * self.far;
        let mut n = Now { eyes: [Quat::IDENTITY; 2], look: [[0.0; 2]; 2], head: self.lag(aim, off, e, s.dt), leap };
        for k in 0..2 {
            let d = s.head.0.inverse() * (point - s.eyes[k]).normalize_or(self.dir);
            // Die Grenzen stehen in einer Datei, `clamp` beendet das Spiel bei vertauschten
            let right = d.x.atan2(-d.z).to_degrees().max(-e.yaw).min(e.yaw);
            let up = d.y.clamp(-1.0, 1.0).asin().to_degrees().max(-e.down).min(e.up);
            n.eyes[k] = Quat::from_rotation_y(-right.to_radians()) * Quat::from_rotation_x(up.to_radians());
            let level = up / if up > 0.0 { e.up } else { e.down };
            n.look[k] = [right / e.yaw * e.lids, level * e.lids];
        }
        self.fresh = false;
        n
    }
    /// Richtung verfolgen: kleine Fehler gleitend, große mit einem Sprung nach kurzer Verzögerung
    fn follow(&mut self, want: Vec3, dt: f32, rng: &mut Rng) -> f32 {
        if self.fresh {
            self.dir = want;
        }
        if let Some((from, t, len)) = &mut self.jump {
            *t += dt;
            let k = (*t / *len).min(1.0);
            // Schneller Anfang, weiches Ende
            let ease = 1.0 - (1.0 - k).powi(3) * (1.0 + 0.4 * k);
            self.dir = Quat::IDENTITY.slerp(Quat::from_rotation_arc(*from, want), ease) * *from;
            if k >= 1.0 {
                self.jump = None;
            }
            return 0.0;
        }
        let off = self.dir.angle_between(want).to_degrees();
        self.late = if off > 1.2 { self.late + dt } else { 0.0 };
        if self.late > if off > 6.0 { 0.11 } else { 0.02 } {
            self.late = 0.0;
            // Dauer nach der Größe des Sprungs: 2,2 ms je Grad und 21 ms
            self.jump = Some((self.dir, 0.0, (0.021 + off * 0.0022) * rng.range(0.95, 1.15)));
            return off;
        }
        self.dir = self.dir.lerp(want, near(12.0, dt)).normalize_or(want);
        0.0
    }
    /// Den nächsten Punkt neben dem Ziel aussuchen
    fn wander(&mut self, s: &See, restless: f32, talk: f32, rng: &mut Rng) {
        self.hold -= s.dt * restless;
        if self.hold > 0.0 {
            return;
        }
        let (mut a, hold) = if s.target.is_some() {
            // Im Gespräch: zwischen beiden Augen und Mund, beim Reden manchmal kurz zur Seite
            if talk > 0.0 && rng.f() < 0.16 {
                ([rng.range(-13.0, 13.0), rng.range(-3.0, 8.0)], rng.range(0.35, 1.0))
            } else {
                ([rng.range(-1.6, 1.6), rng.range(-1.9, 0.9)], rng.range(0.25, 1.5))
            }
        } else {
            ([rng.range(-17.0, 17.0), rng.range(-9.0, 5.0)], rng.range(0.6, 3.2))
        };
        // Meist nur ein kleiner Schritt weiter
        if s.target.is_none() && rng.f() < 0.55 {
            a = [self.aside[0] + rng.range(-4.0, 4.0), self.aside[1] + rng.range(-2.5, 2.5)];
        }
        (self.aside, self.hold) = ([a[0].clamp(-20.0, 20.0), a[1].clamp(-12.0, 9.0)], hold);
    }
    /// Der Kopf folgt Blicken ohne Ziel träge und nur zum Teil. Auf ein Ziel dreht ihn der Körper selbst.
    fn lag(&mut self, aim: Option<Vec3>, off: [f32; 2], e: &EyesDesc, dt: f32) -> [f32; 2] {
        let share = if aim.is_some() { 0.12 } else { e.head * 0.6 };
        let k = near(3.2, dt);
        self.head[0] += (-off[0] * share - self.head[0]) * k;
        self.head[1] += (off[1] * share - self.head[1]) * k;
        self.head
    }
}
