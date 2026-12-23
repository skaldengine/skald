//! Füße feststellen: Steht ein Fuß in der Aufnahme, bleibt sein Ballen in der Welt, wo er aufgesetzt hat. Höhe und
//! Neigung kommen vom Boden darunter. Wechselt die Bewegung, macht er einen kleinen Schritt, statt zu rutschen.
use super::{
    super::{
        animator::{Animator, Footfall, Frame},
        legs::Foot,
        math::smooth,
        tread::Sole,
    },
    body::Body,
    inertia::Off,
    map::RigMap,
    source::SoleState,
};
use glam::{Quat, Vec3};
use skald_asset::motion::Human as H;

/// So weit darf ein stehender Fuß von der Stelle abweichen, die die Aufnahme will, bevor er nachgibt
const SLACK: f32 = 0.20;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Plant {
    held: bool,
    /// Festgehaltener Ort des Ballens
    lock: Vec3,
    /// Zuletzt gezeigter Ballen, die Höhe darin zählt ab dem Boden
    ball: Vec3,
    off: Off,
    half: f32,
    /// Länge des Ausgleichsschritts
    step: f32,
    pub yaw: f32,
}
impl super::Motion {
    /// Nachmessen, wie weit stehende Füße rutschen, an den fertigen Knochen
    pub(super) fn measure(&mut self, global: &[(Quat, Vec3)], planted: bool, dt: f32) {
        self.slide = 0.0;
        for k in 0..2 {
            let toe = self.map.bone[H::TOE[k]].filter(|_| planted && self.plants[k].rests());
            let now = toe.map(|b| global[b].1);
            if let (Some(a), Some(b)) = (std::mem::replace(&mut self.stood[k], now), now)
                && dt > 1e-5
            {
                self.slide = self.slide.max((b - a).with_y(0.0).length() / dt);
            }
        }
    }
}
impl Plant {
    pub fn shift(&mut self, by: Vec3) {
        self.lock += by;
        self.ball += by.with_y(0.0);
    }
    pub fn ride(&mut self, carry: &dyn Fn(Vec3) -> Vec3) {
        (self.lock, self.ball) = (carry(self.lock), carry(self.ball).with_y(self.ball.y));
    }
    /// Ort, an dem der Ballen festgehalten wird
    pub fn standing(&self) -> Option<Vec3> {
        self.held.then_some(self.lock)
    }
    /// Liegt auf: rollt nicht gerade über die Zehen ab und ist nicht in einem Ausgleichsschritt in der Luft
    fn rests(&self) -> bool {
        self.held && self.ball.y < 0.015 && !(self.step > 0.0 && self.off.x.with_y(0.0).length() > 0.02 * self.step)
    }
    /// Wo er gerade steht, für Bewegungen, die ihre Füße selbst setzen
    pub fn ground(&self) -> Vec3 {
        self.ball
    }
    /// Von hier aus geht es weiter: Eine andere Bewegung hat den Fuß geführt.
    pub fn note(&mut self, ball: Vec3, yaw: f32) {
        *self = Self { ball, yaw, ..Self::default() };
    }
    fn catch_up(&mut self, to: Vec3, half: f32, step: bool) {
        let x = self.ball - to;
        self.off = Off { x, v: Vec3::ZERO };
        let far = x.with_y(0.0).length();
        (self.half, self.step) = (half, if step && far > 0.06 { far } else { 0.0 });
    }
    /// Ort des Ballens in diesem Bild. `want`: aus der Haltung, y über dem Boden
    fn go(&mut self, want: Vec3, s: &SoleState, cut: Option<f32>, u: f32, dt: f32) -> Vec3 {
        let far = |a: Vec3, b: Vec3| (a - b).with_y(0.0).length();
        let mut to = want;
        match (s.down, cut) {
            (true, Some(fade)) => {
                // Neuer Stand: Liegt er nah genug, bleibt der Fuß einfach stehen
                self.lock = if far(self.ball, want) < 0.5 * SLACK * u { self.ball } else { want };
                self.held = true;
                self.catch_up(self.lock.with_y(want.y), fade * 0.4, true);
            }
            (false, Some(fade)) => {
                self.held = false;
                self.catch_up(want, fade * 0.4, false);
            }
            (true, None) if !self.held => {
                self.lock = if far(self.ball, want) < SLACK * u { self.ball } else { want };
                self.held = true;
                // Weit daneben tritt er dorthin, statt am Boden zu gleiten
                self.catch_up(self.lock.with_y(want.y), 0.05, true);
            }
            (true, None) if far(self.lock, want) > SLACK * u => {
                self.lock = want;
                self.catch_up(want, 0.09, true);
            }
            (false, None) if self.held => {
                self.held = false;
                self.catch_up(want, 0.07, false);
            }
            _ => self.off.decay(self.half.max(0.01), dt),
        }
        if self.held {
            to = self.lock.with_y(want.y);
        }
        let mut at = to + self.off.x;
        if self.step > 0.0 {
            let q = (self.off.x.with_y(0.0).length() / self.step).min(1.0);
            at.y += 4.0 * q * (1.0 - q) * (0.35 * self.step).min(0.12 * u);
        }
        at.y = at.y.max(0.0);
        self.ball = at;
        at
    }
}

/// Höhe eines Ballens, dessen Fuß steht: flach aufliegend null, auf der Ferse stehend die der Haltung
fn roll_off(high: f32) -> f32 {
    high * smooth(((high - 0.03) / 0.04).clamp(0.0, 1.0))
}
/// Lage des Ballens zum Fußgelenk
pub(super) fn ball_of(f: &Frame, map: &RigMap, k: usize) -> Vec3 {
    let (foot, toe) = (map.bone[H::FOOT[k]].unwrap_or(0), map.bone[H::TOE[k]]);
    toe.map_or(Vec3::new(0.0, -0.055, -0.14) * f.u, |t| f.off(t, foot))
}

impl Animator {
    /// Beide Füße auf den Boden bringen. Die Knochen stehen schon, wie die Haltung sie will.
    pub(super) fn plant(
        &mut self,
        f: &Frame,
        map: &RigMap,
        plants: &mut [Plant; 2],
        soles: &[SoleState; 2],
        cut: Option<f32>,
        body: &Body,
    ) -> [Foot; 2] {
        // Längere Schritte: Füße in Laufrichtung weiter vom Körper weg, stehend wie schwingend
        let along = f.i.vel.with_y(0.0).normalize_or_zero();
        let wide = |p: Vec3| p + along * (p - f.i.pos).dot(along) * (body.stride - 1.0);
        let low = body.low() * self.life.lift();
        [0, 1].map(|k| {
            let (r, ankle) = self.global[map.bone[H::FOOT[k]].unwrap_or(0)];
            let to_ball = ball_of(f, map, k);
            let rest = (f.rig.ankle * f.i.scale + to_ball.y).max(0.0);
            let ball = wide(ankle + r * to_ball);
            let s = &soles[k];
            let high = (ball.y - f.i.pos.y - rest).max(0.0);
            // Ein stehender Fuß liegt auf. Steht er nur auf der Ferse, rollt er noch ab
            let high =
                if s.down { roll_off(high / f.u) * f.u } else { high * (1.0 + (low - 1.0) * (s.air * 5.0).min(1.0)) };
            let p = &mut plants[k];
            if self.fresh {
                p.note(ball.with_y(high), 0.0);
            }
            let was = p.held;
            let cut = if self.fresh { None } else { cut };
            let at = p.go(ball.with_y(high), s, cut, f.u, f.dt);
            let ahead = r * Vec3::NEG_Z;
            let yaw = (-ahead.x).atan2(-ahead.z).to_degrees();
            p.yaw = yaw;
            if p.held && !was && !self.fresh && cut.is_none() {
                let force = 0.55 + 0.1 * (f.i.vel.length() / f.u).min(7.0);
                self.falls.push(Footfall { pos: at, yaw, right: k == 1, force, on: 0 });
            }
            let land = wide(f.root(s.land * f.u));
            let move_ = (!s.down).then_some(s.air.clamp(0.0, 1.0));
            let g = self.tread(f, k, &Sole { at, yaw, move_, to: if s.down { at } else { land } });
            for s in self.falls.iter_mut().filter(|s| s.right == (k == 1)) {
                (s.pos.y, s.on) = (g.y, g.entity);
            }
            let up = Vec3::Y.lerp(g.normal, if s.down { 1.0 } else { 0.35 }).normalize();
            let rot = Quat::from_rotation_arc(Vec3::Y, up) * r;
            let ball = Vec3::new(at.x, g.y + at.y + rest, at.z);
            Foot::placed(ball - rot * to_ball, g.y, rot)
        })
    }
    /// Beine an die Füße anpassen, Knie und Drehung um die Längsachse bleiben, wie die Aufnahme sie hat. Dazu, wie
    /// weit jeder Fuß auf den Ballen gerollt ist: Die Zehen bleiben liegen
    pub(super) fn fit_legs(&mut self, f: &Frame, map: &RigMap, feet: &[(Foot, Quat); 2]) {
        for (k, (foot, roll)) in feet.iter().enumerate() {
            let get = |i: usize| map.bone[i];
            let (Some(a), Some(b), Some(c)) = (get(H::LEG[k]), get(H::SHIN[k]), get(H::FOOT[k])) else { continue };
            let toe = map.bone[H::TOE[k]].map(|t| (t, self.global[c].0.inverse() * self.global[t].0));
            let ahead = self.global[a].0 * Vec3::NEG_Z;
            let full = f.off(b, a).length() + f.off(c, b).length();
            // Gestaucht ist der Weg damit schon, `bend` richtet nur noch aus
            let to = straight_up(self.global[a].1, foot.ankle, full, 0.985);
            bend(&mut self.global, [a, b, c], to, ahead, 0.9999);
            self.global[c].0 = foot.rot;
            if let Some((t, q)) = toe {
                self.global[t] = (roll.inverse() * foot.rot * q, self.global[c].1 + foot.rot * f.off(t, c));
            }
        }
    }
}
/// So lang wird ein Glied, das `raw` weit reichen soll: Ab `soft` seiner Länge `full` streckt es sich immer zäher
fn stretched(raw: f32, full: f32, soft: f32) -> f32 {
    let edge = full * soft;
    if raw > edge { edge + (full - edge) * (1.0 - (-(raw - edge) / (full - edge)).exp()) } else { raw }
}
/// Reicht ein Bein nicht bis `to`, bleibt der Fuß über seiner Stelle und hängt ein wenig höher. Zöge ihn das Bein zur
/// Hüfte, rutschte er über den Boden, solange die Hüfte noch nachsinkt
fn straight_up(hip: Vec3, to: Vec3, full: f32, soft: f32) -> Vec3 {
    let d = to - hip;
    let (raw, flat) = (d.length(), d.with_y(0.0).length());
    let l = stretched(raw, full, soft);
    if raw - l < 1e-6 || d.y >= 0.0 {
        return to;
    }
    let up = -d.y - (l * l - flat * flat).max(0.0).sqrt();
    to + Vec3::Y * up.clamp(0.0, 0.12 * full)
}
/// Zwei Knochen samt Ende auf `to` richten. Der Knick bleibt in seiner Ebene, `side` hilft, wo keiner ist.
pub(super) fn bend(g: &mut [(Quat, Vec3)], [a, b, c]: [usize; 3], to: Vec3, side: Vec3, soft: f32) {
    let (p, q, r) = (g[a].1, g[b].1, g[c].1);
    let (la, lb) = (p.distance(q), q.distance(r));
    let (full, d) = (la + lb, to - p);
    let raw = d.length().max(1e-4);
    let dir = d / raw;
    let l = stretched(raw, full, soft).max((la - lb).abs() + 1e-3);
    let old = (r - p).normalize_or(dir);
    let out = (q - p) - old * (q - p).dot(old);
    // Fast gestreckt sagt die Lage des Knies nichts mehr, dann zählt `side`
    let out = Quat::from_rotation_arc(old, dir) * (out + side.normalize_or_zero() * 0.02 * full);
    let out = (out - dir * out.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let x = (la * la - lb * lb + l * l) / (2.0 * l);
    let h = (la * la - x * x).max(0.0).sqrt();
    let (knee, end) = (p + dir * x + out * h, p + dir * l);
    let arc = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y));
    let first = arc(q - p, knee - p);
    let second = arc(first * (r - q), end - knee) * first;
    g[a].0 = (first * g[a].0).normalize();
    g[b] = ((second * g[b].0).normalize(), knee);
    g[c] = ((second * g[c].0).normalize(), end);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_standing_foot_does_not_slide() {
        let mut p = Plant::default();
        let (down, up) = (SoleState { down: true, ..Default::default() }, SoleState::default());
        p.note(Vec3::ZERO, 0.0);
        let first = p.go(Vec3::ZERO, &down, None, 1.0, 0.016);
        // Die Aufnahme rutscht 12 cm, der Fuß nicht
        for k in 0..30 {
            let at = p.go(Vec3::X * 0.004 * k as f32, &down, None, 1.0, 0.016);
            assert!(at.distance(first) < 1e-4, "{at}");
        }
        // Beim Abheben holt er sie ein, ohne zu springen
        let mut last = first;
        for _ in 0..30 {
            let at = p.go(Vec3::new(0.12, 0.05, 0.0), &up, None, 1.0, 0.016);
            assert!(at.distance(last) < 0.05, "{at}");
            last = at;
        }
        assert!((last.x - 0.12).abs() < 2e-3);
    }
    #[test]
    fn a_leg_too_short_lifts_the_foot_but_does_not_pull_it() {
        let (to, mut last) = (Vec3::new(0.0, -0.85, -0.3), None::<Vec3>);
        // Die Hüfte sinkt nach, der Fuß bleibt über seiner Stelle
        for k in 0..=20 {
            let hip = Vec3::Y * (0.08 - 0.008 * k as f32);
            let at = straight_up(hip, to, 0.9, 0.985);
            assert!((at - to).with_y(0.0).length() < 1e-6 && at.y >= to.y && at.distance(hip) < 0.9, "{at}");
            assert!(last.is_none_or(|l| l.y >= at.y - 1e-6 && l.distance(at) < 0.012), "{last:?} {at}");
            last = Some(at);
        }
        assert!(last.unwrap().distance(to) < 1e-6);
    }
    #[test]
    fn a_standing_foot_rolls_from_the_heel() {
        assert_eq!((roll_off(0.0), roll_off(0.02)), (0.0, 0.0));
        assert!([0.08, 0.5, 2.0].iter().all(|h| roll_off(*h) == *h));
    }
    #[test]
    fn bend_reaches_and_keeps_the_knee_in_front() {
        let i = Quat::IDENTITY;
        let mut g = vec![(i, Vec3::Y), (i, Vec3::new(0.0, 0.55, -0.02)), (i, Vec3::Y * 0.1)];
        let to = Vec3::new(0.1, 0.35, -0.2);
        bend(&mut g, [0, 1, 2], to, Vec3::NEG_Z, 0.985);
        assert!(g[2].1.distance(to) < 1e-4 && g[1].1.z < -0.2, "{:?}", g);
        assert!((g[0].1.distance(g[1].1) - 0.4504).abs() < 1e-3);
    }
}
