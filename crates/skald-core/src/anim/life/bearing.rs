//! Gewicht, Blick voraus und unebener Boden: was aus dem Weg der Figur folgt, ohne dass ein Skript etwas sagt.
use super::{ARM, Beat, CHEST, HEAD, LifeDesc, NECK, Posture, SPINE};
use crate::anim::{
    animator::Frame,
    legs::Foot,
    math::{damp, swing_out, wrap},
};
use glam::Vec3;

/// Weiter dreht sich der Kopf nicht voraus, Bogenmaß
const AHEAD: f32 = 1.05;

/// So viel davon sieht man noch, siehe `Input::coarse`: bis 26 m alles, ab 40 m nichts mehr
fn seen(f: &Frame) -> f32 {
    ((1.0 - f.i.coarse) * 2.0).clamp(0.0, 1.0)
}

#[derive(Clone, Debug, Default)]
pub(super) struct Bearing {
    /// Weg und Blickrichtung im letzten Bild, in der Welt
    vel: Vec3,
    yaw: f32,
    /// Geglättete Beschleunigung in Figurachsen, m/s² bei 1,80 m
    push: Vec3,
    /// Hüfte und Rumpf an ihren Federn: Abweichung vom Ziel, Tempo, Ziel
    sink: [Vec3; 3],
    trunk: [Vec3; 3],
    /// Kopf und Brust voraus, Bogenmaß, links positiv
    head: f32,
    chest: f32,
    /// Wie uneben es zuletzt war, 0..1, und wie steil der Weg ist, Höhe je Meter
    pub rough: f32,
    grade: f32,
    /// Wie viel Vorsicht man ihr gerade ansieht, folgt `rough` weich
    care: f32,
    /// Sie war so weit weg, dass niemand etwas davon sah
    away: bool,
    was: [bool; 2],
    /// So schnell fiel sie im letzten Bild, m/s bei 1,80 m
    fall: f32,
}
/// Feder zu einem Ziel, das sich bewegt
fn follow(s: &mut [Vec3; 3], goal: Vec3, rate: f32, soft: f32, dt: f32) -> Vec3 {
    s[0] += s[2] - goal;
    s[2] = goal;
    let [x, v, _] = s;
    swing_out(x, v, rate, soft, dt);
    goal + s[0]
}
impl Bearing {
    /// `free`: Sie geht auf eigenen Beinen. `room`: So viel Raum lässt eine Handlung, 0..1
    pub fn step(
        &mut self,
        d: &LifeDesc,
        f: &Frame,
        b: &Beat,
        (fresh, free, room): (bool, bool, f32),
        out: &mut Posture,
    ) {
        if d.weight <= 0.0 && d.lead <= 0.0 && d.uneven <= 0.0 {
            return;
        }
        let (dt, vel, near) = (f.dt, f.i.vel / f.u.max(1e-3), seen(f));
        if near <= 0.0 {
            // Kommt sie wieder näher, setzt alles neu an
            *self = Self { away: true, rough: self.rough * (-2.0 * dt).exp(), ..Self::default() };
            return;
        }
        if fresh || self.away {
            let care = if fresh { self.rough } else { 0.0 };
            *self = Self { vel, yaw: f.i.yaw, was: b.stands, rough: self.rough, care, ..Self::default() };
        }
        let known = dt > 1e-5;
        let a = if known { f.ry.inverse() * (vel - self.vel) / dt } else { Vec3::ZERO };
        let turn = if known { (wrap(f.i.yaw - self.yaw).to_radians() / dt).clamp(-6.0, 6.0) } else { 0.0 };
        (self.vel, self.yaw) = (vel, f.i.yaw);
        let ground = free && !f.i.airborne;
        if d.weight > 0.0 {
            let a = if ground { a.with_y(0.0).clamp_length_max(14.0) } else { Vec3::ZERO };
            self.push += (a - self.push) * damp(9.0, dt);
            self.weigh(d.weight * near, f.ry.inverse() * vel, dt, out);
        }
        if d.lead > 0.0 {
            let face = f.i.go.face.map_or(0.0, |y| wrap(y - f.i.yaw).to_radians());
            let room = if b.looks || !free { 0.0 } else { room };
            self.lead((face, turn, b.own), d.lead * room * near, dt, out);
        }
        self.rough *= (-0.35 * dt).exp();
        self.care += (self.rough - self.care) * damp(5.0, dt);
        let k = self.care * d.uneven.min(2.0) * near * if ground { 1.0 } else { 0.0 };
        if k > 0.01 {
            // Etwas tiefer, die Arme zum Ausgleichen, und der Blick sucht den nächsten Tritt
            out.root.y -= 0.025 * k;
            let down = if b.looks { 0.0 } else { -0.10 * k * room };
            out.turn[NECK].x += down;
            out.turn[HEAD].x += down;
            out.turn[ARM[0]].z -= 0.14 * k * room;
            out.turn[ARM[1]].z += 0.14 * k * room;
        }
    }
    fn weigh(&mut self, w: f32, go: Vec3, dt: f32, out: &mut Posture) {
        let way = go.with_y(0.0).normalize_or_zero();
        let along = self.push.dot(way);
        let (brake, start) = ((-along).max(0.0), along.max(0.0));
        let side = (self.push - way * along).length();
        let low = (0.0055 * brake + 0.0025 * start + 0.0030 * side).min(0.07);
        let sink = follow(&mut self.sink, Vec3::NEG_Y * low * w, 13.0, 0.55, dt);
        // Beim Bremsen will der Rumpf weiter, beim Anlaufen hängt er nur ein wenig nach
        let k = if brake > start { 0.010 } else { 0.0035 };
        let goal = Vec3::new(-self.push.z * k, 0.0, self.push.x * 0.006) * w;
        let t = follow(&mut self.trunk, goal, 9.0, 0.45, dt);
        out.root += sink;
        out.turn[SPINE] += t * 0.5;
        out.turn[CHEST] += t * 0.5;
        out.turn[NECK] -= t * 0.3;
        out.turn[HEAD] -= t * 0.3;
    }
    /// Eine Landung geht in die Knie und in den Rücken, je tiefer der Fall, desto weiter. Nur für Figuren ohne Aufnahmen,
    /// die anderen bringen ihre Landung mit
    pub fn land(&mut self, w: f32, free: bool, f: &Frame) {
        if f.i.airborne && free {
            self.fall = -f.i.go.up / f.u.max(1e-3);
            return;
        }
        let hard = (std::mem::take(&mut self.fall) - 1.5).clamp(0.0, 8.0) * w * seen(f);
        if free && hard > 0.0 {
            // Die Federn kommen damit gut zwei Zentimeter und zwei Grad je m/s weit
            self.sink[1].y -= 0.55 * hard;
            self.trunk[1].x -= 0.50 * hard;
        }
    }
    /// `face`: Drehung, die noch fehlt, `turn`: wie schnell sie sich dreht, `own`: was die Haltung davon schon zeigt
    fn lead(&mut self, (face, turn, own): (f32, f32, f32), w: f32, dt: f32, out: &mut Posture) {
        // Fast hinter ihr sind beide Wege gleich weit, dann bleibt sie bei dem, den sie angefangen hat
        let face = if face.abs() > 2.6 && face * self.head < 0.0 { -face } else { face };
        let goal = (face * 0.75 + turn * 0.20).clamp(-AHEAD, AHEAD) * w;
        self.head += (goal - self.head) * damp(9.0, dt);
        self.chest += (goal - self.chest) * damp(4.0, dt);
        if self.head.abs().max(self.chest.abs()) < 1e-3 {
            return;
        }
        let chest = self.chest * 0.22;
        out.turn[SPINE].y += chest * 0.4;
        out.turn[CHEST].y += chest * 0.6;
        let want = self.head * 0.84 - chest;
        let need = if want * own > 0.0 { want.signum() * (want.abs() - own.abs()).max(0.0) } else { want };
        out.turn[NECK].y += need * 0.5;
        out.turn[HEAD].y += need * 0.5;
    }
    /// Tritt ein Fuß höher oder tiefer auf, als der Weg erwarten ließ, ist der Boden uneben
    pub fn feel(&mut self, f: &Frame, feet: &[Foot; 2], stands: [bool; 2]) {
        let was = std::mem::replace(&mut self.was, stands);
        let (speed, near) = (f.i.vel.length(), seen(f));
        if f.i.airborne || speed < 0.3 * f.u || near <= 0.0 {
            return;
        }
        self.grade += ((f.i.go.up / speed).clamp(-1.0, 1.0) - self.grade) * damp(5.0, f.dt);
        let way = f.i.vel / speed;
        for k in (0..2).filter(|k| stands[*k] && !was[*k]) {
            let ahead = (feet[k].ankle - f.i.pos).with_y(0.0).dot(way);
            let miss = (feet[k].level - f.i.pos.y - ahead * self.grade).abs() / f.u.max(1e-3);
            let bad = ((miss - 0.02) / 0.09).clamp(0.0, 1.0);
            self.rough += (bad * near - self.rough) * 0.5;
        }
    }
}
