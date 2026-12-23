//! Ein Fahrer: lenkt ein echtes Auto mit denselben Pedalen wie der Spieler die Ideallinie entlang, überholt, lässt Platz
//! und macht Fehler. Alles, was er weiß, sieht man auch von außen.
use crate::{
    Car, G, Pedals,
    track::{Line, Pace, Road},
};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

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
#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub s: f32,
    pub t: f32,
    /// Tempo entlang der Strecke
    pub v: f32,
    /// Halbe Länge und Breite
    pub half: Vec2,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Slip {
    None,
    /// Bremst zu spät
    Late,
    /// Kommt von der Linie ab
    Wide,
    /// Geht vom Gas
    Lift,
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
}

impl Pilot {
    pub fn new(mood: Mood, seed: u64) -> Self {
        let dice = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        Self { mood, dice, aside: 0.0, slip: Slip::None, left: 0.0, stuck: 0.0, back: 0.0, lost: 0.0 }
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
        let Some(me) = r.place(at) else {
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
        let room = c.half - half - 0.25;
        let line = l.read(&l.t, me.s) + self.mood.line;
        let (want, most) = self.traffic(r, me.s, me.t, along, line, room, half, car.desc.size[0] * 0.5, near, pace, l);
        let wide = if self.slip == Slip::Wide { -1.4 * l.read(&l.k, me.s + v).signum() } else { 0.0 };
        let goal = (want + wide).clamp(-room - 0.5, room + 0.5) - line;
        let rate = (0.6 + v.max(0.0) * 0.055).min(3.2) * (0.8 + 0.5 * self.mood.brave) * dt;
        self.aside += (goal - self.aside).clamp(-rate, rate);

        // Lenken: Krümmung der Linie voraus und zurück zur Linie
        let quick = v.max(5.0);
        let see = me.s + quick * 0.10 + 1.0;
        let off = me.t - (line + self.aside);
        let ds = 3.0 + v * 0.08;
        let lean = (l.read(&l.t, r.wrap(me.s + ds)) - l.read(&l.t, me.s)) / ds;
        let course = if flat.length() > 2.0 {
            flat
        } else {
            let f = car.forward();
            Vec2::new(f.x, f.z)
        };
        let turn = c.t.perp_dot(course).atan2(c.t.dot(course)) - lean.atan();
        let w = 2.4f32.min(quick * 0.22);
        let bend = l.read(&l.k, r.wrap(see)) - (w / quick).powi(2) * off.clamp(-6.0, 6.0) - 1.7 * w / quick * turn;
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
        let steer = (angle / lock).clamp(-1.0, 1.0);

        // Tempo
        let near_v = l.read(&pace.v, r.wrap(me.s + v * 0.06));
        let next = l.read(&pace.v, r.wrap(me.s + v * 0.06 + 4.0));
        let k = l.read(&l.k, me.s);
        let inside = (1.0 - k * (me.t - line)).clamp(0.5, 1.3).sqrt();
        let mut target = near_v * inside.min(1.0) * if self.slip == Slip::Late { 1.07 } else { 1.0 };
        // Weiter außen als die Linie, oder bald: Nur langsamer kommt er wieder nach innen
        let out = ((off + turn * v * 0.7) * -k.signum()).max(0.0) * crate::smooth(0.002, 0.008, k.abs());
        target *= 1.0 - (out * 0.045).min(0.25);
        target = target.min(most).min(self.mood.pace.unwrap_or(f32::MAX));
        let ahead = (next - near_v) / 4.0 * v;
        let lost = target - v;
        let hold = car.tyres[0].desc.grip * G * 0.9;
        let mut p = Pedals { steer, pilot: true, ..Default::default() };
        if lost > -0.25 && ahead > -1.5 {
            p.throttle = (lost * 0.7 + 0.35).clamp(0.0, 1.0);
        } else {
            p.brake = ((-ahead).max(0.0) / hold - lost * 0.22).clamp(0.0, 1.0);
        }
        // Untersteuern: weniger Gas hilft mehr als mehr Lenkung
        let push = car.out.wheels[0].slip.max(car.out.wheels[1].slip);
        if push > 1.02 {
            p.throttle *= (1.0 - (push - 1.02) * 1.6).clamp(0.15, 1.0);
        }
        if self.slip == Slip::Lift && v > 12.0 {
            p.throttle = 0.0;
        }
        let long = car.desc.size[0] * 0.5;
        let behind = near.iter().any(|o| (-2.0 * long - 2.5..0.0).contains(&r.gap(me.s, o.s)));
        self.free(&mut p, car, target, behind, dt);
        p
    }
    fn err(&mut self, dt: f32, v: f32, pressed: bool) {
        self.left -= dt;
        if self.left > 0.0 {
            return;
        }
        self.slip = Slip::None;
        if v < 12.0 {
            return;
        }
        let often = self.mood.mistakes * if pressed { 0.12 } else { 0.05 };
        if self.roll() < often * dt {
            let kind = self.roll();
            self.slip = if kind < 0.45 {
                Slip::Late
            } else if kind < 0.8 {
                Slip::Wide
            } else {
                Slip::Lift
            };
            self.left = 0.8 + self.roll() * 1.6;
        }
    }
    /// Querlage und Höchsttempo wegen anderer Autos
    #[allow(clippy::too_many_arguments)]
    fn traffic(
        &self,
        r: &Road,
        s: f32,
        t: f32,
        v: f32,
        line: f32,
        room: f32,
        half: f32,
        long: f32,
        near: &[Other],
        pace: &Pace,
        l: &Line,
    ) -> (f32, f32) {
        let mut want = line;
        let mut most = f32::MAX;
        let brave = self.mood.brave;
        let here = line + self.aside;
        // Nächster vor uns, der im Weg ist
        let ahead = near
            .iter()
            .map(|o| (r.gap(s, o.s) - long - o.half.x, o))
            .filter(|(d, o)| *d > -1.0 && *d < 10.0 + (v - o.v).max(0.0) * 2.2 + v * 0.35)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((gap, o)) = ahead {
            let clear = half + o.half.y + 0.45;
            let mine = l.read(&pace.v, s);
            let faster = mine > o.v + 0.5 - brave || v > o.v + 1.0;
            let bend = l.read(&l.k, r.wrap(s + v * 1.2));
            let free = |x: f32| {
                x.abs() < room
                    && near.iter().all(|q| {
                        let d = r.gap(s, q.s);
                        d < -long - q.half.x - 1.0 || d > gap + 22.0 || (q.t - x).abs() > half + q.half.y + 0.2
                    })
            };
            let sides = [o.t - clear, o.t + clear];
            // Innen in der nächsten Kurve zählt, und wer schon neben ihm ist, bleibt dort
            let cost =
                |x: f32| (x - here).abs() - 1.5 * (x - o.t).signum() * bend.signum() * (bend.abs() * 100.0).min(1.0);
            let best = sides.into_iter().filter(|x| free(*x)).min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
            let blocked = (o.t - here).abs() < clear;
            match best {
                Some(x) if faster && blocked => want = x,
                Some(_) if !blocked && faster => want = if (o.t - line).abs() < clear { here } else { line },
                _ => (),
            }
            // Solange er nicht vorbei kann, Abstand halten
            if (o.t - t).abs() < half + o.half.y + 0.15 {
                let safe = 1.2 + (1.0 - brave) * 2.5 + v * 0.05 * (1.4 - brave);
                let left = gap - safe;
                // Von weit her so, dass die Bremse reicht
                most = o.v + if left < 0.0 { left * 1.6 } else { (left * 0.9).min((left * 14.0).sqrt()) };
            }
        }
        // Neben uns: Platz lassen
        for o in near {
            let d = r.gap(s, o.s).abs();
            if d < long + o.half.x + 0.8 {
                let clear = half + o.half.y + 0.35;
                if o.t > t { want = want.min(o.t - clear) } else { want = want.max(o.t + clear) }
            }
        }
        (want.clamp(-room - 0.3, room + 0.3), most.max(0.0))
    }
    /// Festgefahren: ein Stück zurück und noch einmal
    fn free(&mut self, p: &mut Pedals, car: &Car, target: f32, behind: bool, dt: f32) {
        let v = car.speed();
        if self.back > 0.0 {
            self.back -= dt;
            *p = Pedals { brake: 0.8, steer: -p.steer, pilot: true, ..Default::default() };
            return;
        }
        let stands = v.abs() < 1.2 && target > 3.0;
        let over = car.s.rot.mul_vec3(Vec3::Y).y < 0.3;
        self.stuck = if stands { self.stuck + dt } else { (self.stuck - dt * 2.0).max(0.0) };
        // Auf dem Dach geht gar nichts mehr
        self.lost = if over {
            self.lost + dt * 3.0
        } else if stands {
            self.lost + dt
        } else if v > 4.0 {
            0.0
        } else {
            self.lost
        };
        if self.stuck > 2.2 && (!behind || self.stuck > 6.0) {
            (self.stuck, self.back) = (0.0, 1.8);
        }
    }
}
