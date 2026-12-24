//! Ein Fahrer: lenkt ein echtes Auto mit denselben Pedalen wie der Spieler die Ideallinie entlang, überholt, lässt Platz
//! und macht Fehler. Alles, was er weiß, sieht man auch von außen.
mod halt;
mod slips;
mod traffic;

pub use halt::Stop;

use crate::{
    Car, G, Pedals,
    track::{Line, Pace, Road},
};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use slips::Slip;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mood {
    pub level: f32,
    pub brave: f32,
    pub mistakes: f32,
    pub pace: Option<f32>,
    pub line: f32,
}
impl Default for Mood {
    fn default() -> Self {
        Self { level: 0.8, brave: 0.5, mistakes: 0.1, pace: None, line: 0.0 }
    }
}
impl Mood {
    /// Anteil der Haftung, den er zu benutzen wagt
    pub fn use_of_grip(&self) -> f32 {
        0.62 + 0.33 * self.level.clamp(0.0, 1.2)
    }
}
/// Ein anderes Auto auf der Strecke
#[derive(Clone, Copy, Debug, Default)]
pub struct Other {
    pub s: f32,
    pub t: f32,
    /// Tempo entlang der Strecke
    pub v: f32,
    /// Halbe Länge und Breite
    pub half: Vec2,
    /// So viele Meter hat es im ganzen Rennen mehr hinter sich als wir
    pub lead: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pilot {
    pub mood: Mood,
    dice: u64,
    /// Meter neben der Ideallinie, die er gerade fährt
    aside: f32,
    slip: Slip,
    left: f32,
    stuck: f32,
    back: f32,
    /// Sekunden, seit denen er nicht mehr von allein weiterkommt
    pub lost: f32,
    /// Er will an die Box
    #[serde(default)]
    pub stop: Option<Stop>,
    /// Seine Handschrift: Damit liegen seine kleinen Abweichungen von der Linie fest
    #[serde(default)]
    hand: f32,
    /// Er macht innen zu: Seite und wie viele Sekunden schon
    #[serde(default)]
    guard: (f32, f32),
    /// Er fährt eng um einen herum, der im Weg steht
    #[serde(default)]
    round: bool,
    /// So schnell will er hier gerade sein, m/s
    #[serde(default)]
    pub want: f32,
}

impl Pilot {
    pub fn new(mood: Mood, seed: u64) -> Self {
        let dice = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let hand = (dice >> 44) as f32 / (1u64 << 20) as f32 * std::f32::consts::TAU;
        let (aside, slip, left) = (0.0, Slip::None, 0.0);
        let (stuck, back, lost) = (0.0, 0.0, 0.0);
        let (stop, guard, round, want) = (None, (0.0, 0.0), false, 0.0);
        Self { mood, dice, aside, slip, left, stuck, back, lost, stop, hand, guard, round, want }
    }
    /// Wieder auf der Aufstellung: Wo er eben noch hinwollte, zählt nicht mehr, auch nicht der Halt an der Box
    pub fn afresh(&mut self) {
        (self.aside, self.slip, self.left, self.stop) = (0.0, Slip::None, 0.0, None);
        (self.stuck, self.back, self.lost, self.guard) = (0.0, 0.0, 0.0, (0.0, 0.0));
        self.round = false;
    }
    /// Kleine Eigenheiten je Stelle der Strecke, −1 bis 1, jede Runde dieselben
    fn habit(&self, s: f32, over: f32) -> f32 {
        ((s / over + self.hand).sin() + (s / over * 2.7 + self.hand * 5.0).sin()) * 0.5
    }
    /// Wie weit er vom Besten entfernt ist
    fn rough(&self) -> f32 {
        (1.1 - self.mood.level).clamp(0.05, 1.0)
    }
    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        (self.dice >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Pedale für diesen Schritt. `pace` gehört zu diesem Auto und dieser Linie
    pub fn drive(&mut self, car: &Car, r: &Road, l: &Line, pace: &Pace, near: &[Other], dt: f32) -> Pedals {
        let at = car.origin();
        self.want = 0.0;
        let Some(me) = r.place(at) else {
            // Über das Ende einer Etappe hinausgerollt: Dort bleibt er
            if r.beyond(at) {
                self.lost = 0.0;
                let brake = if car.speed() > 0.6 { 1.0 } else { 0.0 };
                return Pedals { brake, hand: 1.0 - brake, pilot: true, ..Default::default() };
            }
            self.lost += dt;
            return Pedals { brake: 1.0, pilot: true, ..Default::default() };
        };
        let v = car.speed();
        let c = r.at(me.s);
        let flat = Vec2::new(car.s.vel.x, car.s.vel.z);
        let along = flat.dot(c.t);
        self.err(dt, v, near.iter().any(|o| (-14.0..0.0).contains(&r.gap(me.s, o.s))));

        // Wohin quer
        let half = car.desc.size[1] * 0.5;
        // Auf einem Weg, der schmaler ist als das Auto, bleibt nur die Mitte
        let room = (c.half - half - 0.25).max(0.0);
        let line = l.read(&l.t, me.s) + self.mood.line;
        self.guard.1 += dt;
        let (want, most) = self.traffic(r, me.s, me.t, along, line, room, half, car.desc.size[0] * 0.5, near, pace, l);
        let stands = self.standing(r, me.s, me.t, car.desc.size[0] * 0.5, half, near);
        self.round &= stands.is_some();
        let wide = if self.slip == Slip::Wide { -1.4 * l.read(&l.k, me.s + v).signum() } else { 0.0 };
        let own = self.habit(me.s, 47.0) * 0.7 * self.rough();
        let goal = (want + wide + own).clamp(-room - 0.5, room + 0.5) - line;
        let rate = (0.6 + v.max(0.0) * 0.055).min(3.2) * (0.8 + 0.5 * self.mood.brave).max(0.0) * dt;
        self.aside += (goal - self.aside).clamp(-rate, rate);

        // Auf dem Weg zur Box gilt deren Gasse statt der Linie
        let pit = self.halt(r, me.s, v);
        let aside = self.aside;
        let way = |s: f32| {
            let line = l.read(&l.t, s) + self.mood.line + aside;
            pit.map_or(line, |(p, stop)| p.way(r, s, stop.stand, line))
        };

        // Lenken: Krümmung der Linie voraus und zurück zur Linie
        let quick = v.max(5.0);
        // Ein Motorrad muss sich erst hineinlegen: Es braucht mehr Voraussicht und eine ruhigere Hand
        let bike = car.desc.lean.is_some();
        let see = me.s + quick * if bike { 0.42 } else { 0.10 } + 1.0;
        let here = way(me.s);
        let off = me.t - here;
        let ds = 3.0 + v * 0.08;
        let lean = (way(r.wrap(me.s + ds)) - here) / ds;
        // Rückwärts zeigt die Bewegung nach hinten, da zählt die Nase
        let course = if flat.length() > 2.0 && v > -0.5 {
            flat
        } else {
            let f = car.forward();
            Vec2::new(f.x, f.z)
        };
        let turn = c.t.perp_dot(course).atan2(c.t.dot(course)) - lean.atan();
        let calm = if bike { 1.3f32 } else { 2.4 }.min(quick * 0.22);
        let w = if self.round { quick * 0.7 } else { calm };
        // Der Wechsel zur Gasse und zum Stand ist selbst eine Kurve
        let swing = pit.map_or(0.0, |(p, stop)| {
            let by = |s: f32| {
                let s = r.wrap(s);
                let line = l.read(&l.t, s) + self.mood.line + aside;
                p.way(r, s, stop.stand, line) - line
            };
            (by(see + 3.0) + by(see - 3.0) - 2.0 * by(see)) / 9.0
        });
        let bend =
            l.read(&l.k, r.wrap(see)) + swing - (w / quick).powi(2) * off.clamp(-6.0, 6.0) - 1.7 * w / quick * turn;
        let local = car.s.rot.inverse() * car.s.vel;
        let spin = (car.s.rot.inverse() * car.s.spin).y;
        let lock = car.desc.steering.lock.to_radians();
        let slow = (car.desc.wheelbase * bend).atan();
        let front = car.desc.wheelbase * (1.0 - car.desc.balance);
        let best = car.tyres[0].desc.peak[0].to_radians();
        // So viel Schräglauf braucht die Querkraft, der Rest folgt der Richtung, in die der Wagen gerade rutscht
        let part = (v * v * bend / (G * car.tyres[0].desc.grip * 0.95)).clamp(-1.0, 1.0);
        let fast = ((local.x - spin * front) / quick).atan() + best * 0.5 * part / (1.0 - 0.5 * part.abs());
        let mix = crate::smooth(4.0, 12.0, v);
        let angle = slow + (fast - slow) * mix;
        let steer = if !car.on_wheels() { car.ask(bend) } else { (angle / lock).clamp(-1.0, 1.0) };

        // Tempo
        let near_v = l.read(&pace.v, r.wrap(me.s + v * 0.06));
        let next = l.read(&pace.v, r.wrap(me.s + v * 0.06 + 4.0));
        let k = l.read(&l.k, me.s);
        let inside = (1.0 - k * (me.t - line)).clamp(0.5, 1.3).sqrt();
        let mut target = near_v * inside.min(1.0) * if self.slip == Slip::Late { 1.07 } else { 1.0 };
        target *= 1.0 + self.habit(me.s, 61.0) * 0.03 * self.rough();
        // Weiter außen als die Linie, oder bald: Nur langsamer kommt er wieder nach innen
        let out = ((off + turn * v * 0.7) * -k.signum()).max(0.0) * crate::smooth(0.002, 0.008, k.abs());
        target *= 1.0 - (out * 0.045).min(0.25);
        target = target.min(self.mood.pace.unwrap_or(f32::MAX)).min(if self.round { 4.0 } else { f32::MAX });
        // Hinter einem, der steht, wartet er nicht ewig: Dann zählt es als festgefahren
        let long = car.desc.size[0] * 0.5;
        let out = r.run_out(me.s, long);
        target = target.min(out.unwrap_or(f32::MAX));
        let free = pit.is_none_or(|(p, _)| !p.busy(p.along(r, me.s)));
        let hopes = if free && out.is_none() && self.jammed(r, me.s, long, most, near) { target } else { 0.0 };
        target = target.min(most);
        let ahead = (next - near_v) / 4.0 * v;
        if let Some((p, stop)) = &pit {
            target = target.min(p.most(p.along(r, me.s), stop.stand, !stop.go, 6.5));
        }
        self.want = target;
        let lost = target - v;
        let hold = car.tyres[0].desc.grip * G * 0.9;
        let mut p = Pedals { steer, pilot: true, ..Default::default() };
        if lost > -0.25 && ahead > -1.5 {
            p.throttle = (lost * 0.7 + 0.35).clamp(0.0, 1.0);
        } else {
            p.brake = ((-ahead).max(0.0) / hold - lost * 0.22).clamp(0.0, 1.0);
        }
        // Zum Stehen: Ist er langsam genug, hält ihn die Automatik fest. Länger gebremst legt sie den Rückwärtsgang ein
        if target < 0.5 {
            (p.throttle, p.brake) = (0.0, if v > 0.6 { p.brake.max(0.35) } else { 0.0 });
        }
        // Untersteuern: weniger Gas hilft mehr als mehr Lenkung
        let push = car.out.wheels[0].slip.max(car.out.wheels[1].slip);
        if push > 1.02 {
            p.throttle *= (1.0 - (push - 1.02) * 1.6).clamp(0.15, 1.0);
        }
        self.blunder(&mut p, v, k);
        let behind = near.iter().any(|o| (-2.0 * long - 2.5..0.0).contains(&r.gap(me.s, o.s)));
        self.free(&mut p, car, target.max(hopes), stands, behind, dt);
        p
    }
}
