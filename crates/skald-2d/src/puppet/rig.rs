//! Der Zustand einer Figur: aus welcher Haltung sie kommt, was über der Bewegung liegt, was ein Skript an ihr dreht
//! und was nachschwingt.
use super::{Local, Place, Puppet};
use crate::{Clip, Player};
use glam::{Mat2, Vec2};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rig {
    /// Haltung beim letzten Wechsel, und wie lange er her ist
    from: Vec<Local>,
    age: f32,
    blend: f32,
    /// Bewegung über der anderen, wie stark sie gerade wirkt, und ob sie gehen soll
    pub over: Option<Player>,
    weight: f32,
    leave: bool,
    /// Drehung durch ein Skript, Bogenmaß
    pub add: Vec<f32>,
    /// Ziele durch ein Skript, in der Welt, und wo das an der Figur gerade ist
    pub targets: Vec<Option<Vec2>>,
    goals: Vec<Option<Vec2>>,
    /// Getauschte Teile: das Teil, dessen Bild zu sehen ist, innen `None` = keines
    pub worn: Vec<Option<Option<usize>>>,
    /// Nachschwingen: Winkel und Geschwindigkeit, und wo der Knochen zuletzt war und wie schnell, in der Welt
    swing: Vec<Swing>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Swing {
    angle: f32,
    speed: f32,
    at: Vec2,
    vel: Vec2,
    /// 1: der Ort ist bekannt, 2: auch die Geschwindigkeit
    known: u8,
}
impl Rig {
    pub fn new(p: &Puppet) -> Self {
        Self {
            add: vec![0.0; p.bones.len()],
            targets: vec![None; p.reaches.len()],
            goals: vec![None; p.reaches.len()],
            worn: vec![None; p.parts.len()],
            swing: vec![Swing::default(); p.bones.len()],
            ..Default::default()
        }
    }
    /// Vor einem Wechsel der Bewegung: die jetzige Haltung merken
    pub fn turn_over(&mut self, p: &Puppet, now: &Player, clips: &[Clip], to: usize) {
        self.from = self.base(p, now, clips);
        (self.age, self.blend) = (0.0, p.motions[to].blend);
    }
    /// Klingt aus, was über der Bewegung liegt?
    pub fn leaves(&self) -> bool {
        self.leave
    }
    /// Eine Bewegung darüberlegen, oder mit `None` die laufende beenden
    pub fn play_over(&mut self, clip: Option<usize>, again: bool) {
        match (clip, &mut self.over) {
            (None, _) => self.leave = true,
            (Some(c), Some(o)) => {
                self.leave = false;
                o.play(c, again);
            }
            (Some(c), None) => (self.over, self.weight, self.leave) = (Some(Player::new(c)), 0.0, false),
        }
    }
    /// Ein Schritt. `place`: Ort und Richtungen der Figur in der Welt, je Punkt. `on` wie bei [`Player::step`]
    pub fn step(
        &mut self,
        p: &Puppet,
        now: &Player,
        clips: &[Clip],
        place: [Vec2; 3],
        dt: f32,
        on: impl FnMut(&str, &str),
    ) {
        self.age += dt;
        let ([at, x, y], m) = (place, Mat2::from_cols(place[1], place[2]));
        // Auf nichts zusammengestaucht reicht sie nirgends hin
        let there = if x.perp_dot(y).abs() > 1e-12 { Some(m.inverse()) } else { None };
        for (g, t) in self.goals.iter_mut().zip(&self.targets) {
            *g = t.zip(there).map(|(t, m)| m * (t - at));
        }
        if let Some(o) = &mut self.over {
            o.step(clips, dt, on);
            let m = &p.motions[o.clip];
            // Einmalige gehen von selbst, und zwar so, dass sie mit ihrem Ende auch weg sind
            let c = &clips[o.clip];
            let last = c.once && c.next.is_none() && m.secs - o.time(clips) < m.blend;
            let out = self.leave || o.done || last;
            let by = dt / m.blend.max(1e-3);
            self.weight = if out { self.weight - by } else { self.weight + by }.clamp(0.0, 1.0);
            if self.weight <= 0.0 && (self.leave || o.done) {
                (self.over, self.leave) = (None, false);
            }
        }
        if p.bones.iter().any(|b| b.loose > 0.0) {
            self.sway(p, now, clips, place, dt);
        }
    }
    fn sway(&mut self, p: &Puppet, now: &Player, clips: &[Clip], [at, x, y]: [Vec2; 3], dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let all = self.places(p, now, clips);
        let world = |v: Vec2| at + x * v.x + y * v.y;
        for (i, b) in p.bones.iter().enumerate().filter(|b| b.1.loose > 0.0) {
            let (start, end) = (world(all[i].at), world(p.end(i, &all)));
            let s = &mut self.swing[i];
            let vel = (start - s.at) / dt;
            // Der erste Schritt und ein Sprung an einen anderen Ort sind kein Schwung
            let fresh = s.known == 0 || vel.length() > 60.0;
            let push = if s.known > 1 && !fresh { (vel - s.vel) / dt } else { Vec2::ZERO };
            (s.at, s.vel, s.known) = (start, if fresh { Vec2::ZERO } else { vel }, if fresh { 1 } else { 2 });
            let along = end - start;
            let long = along.length().max(1e-3);
            // Trägheit und Fahrtwind drehen das freie Ende, eine Feder holt es zurück. Gespiegelt dreht es andersherum
            let side = if x.perp_dot(y) < 0.0 { -1.0 } else { 1.0 };
            let turn = -(along.perp_dot(push + s.vel * 2.0)) / (long * long) * 0.35 * side;
            let (stiff, damp) = (30.0 + 220.0 * (1.0 - b.loose), 4.0 + 10.0 * (1.0 - b.loose));
            // Kleine Schritte, damit die Feder bei 20 Bildern je Sekunde nicht aufschaukelt
            let n = (dt * 120.0).ceil().clamp(1.0, 12.0);
            for _ in 0..n as i32 {
                s.speed += (turn.clamp(-400.0, 400.0) - stiff * s.angle - damp * s.speed) * dt / n;
                s.angle = (s.angle + s.speed * dt / n).clamp(-1.3, 1.3);
            }
        }
    }
    /// Haltung der Bewegung, mit Übergang, ohne das, was darüber liegt
    fn base(&self, p: &Puppet, now: &Player, clips: &[Clip]) -> Vec<Local> {
        let mut all = vec![Local::default(); p.bones.len()];
        p.motions[now.clip].apply(clock(now, clips, p), 1.0, &mut all);
        if self.age < self.blend && self.from.len() == all.len() {
            let x = self.age / self.blend;
            let w = x * x * (3.0 - 2.0 * x);
            for (l, f) in all.iter_mut().zip(&self.from) {
                l.turn = f.turn + (l.turn - f.turn) * w;
                l.shift = f.shift.lerp(l.shift, w);
                l.grow = f.grow.lerp(l.grow, w);
            }
        }
        all
    }
    /// Wo jetzt jeder Knochen liegt
    pub fn places(&self, p: &Puppet, now: &Player, clips: &[Clip]) -> Vec<Place> {
        let mut all = self.base(p, now, clips);
        if let Some(o) = &self.over {
            p.motions[o.clip].apply(clock(o, clips, p), self.weight, &mut all);
        }
        for (l, a) in all.iter_mut().zip(&self.add) {
            l.turn += a;
        }
        for (r, own) in p.reaches.iter().zip(&self.goals) {
            let goal = own.or_else(|| r.goal.map(|g| p.places(&all)[g].at));
            goal.into_iter().for_each(|g| p.solve(r, g, &mut all));
        }
        for (l, s) in all.iter_mut().zip(&self.swing) {
            l.turn += s.angle;
        }
        p.places(&all)
    }
    /// Welches Teil an der Stelle des Teils `i` zu sehen ist
    pub fn shown(&self, p: &Puppet, i: usize, now: &Player, clips: &[Clip]) -> Option<usize> {
        if let Some(w) = self.worn[i] {
            return w;
        }
        let of = |c: &Player| {
            let (_, keys) = p.motions[c.clip].show.iter().find(|s| s.0 == i)?;
            let t = clock(c, clips, p);
            keys.iter().rev().find(|k| k.0 <= t).map(|k| k.1)
        };
        let own = if p.parts[i].hidden { None } else { Some(i) };
        self.over.as_ref().and_then(of).or_else(|| of(now)).unwrap_or(own)
    }
}
/// Zeit in der Bewegung. Wer angekommen ist, steht am Ende
fn clock(c: &Player, clips: &[Clip], p: &Puppet) -> f32 {
    if c.done { p.motions[c.clip].secs } else { c.time(clips) }
}
