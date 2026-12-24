//! Ein geplanter Weg über ein Hindernis: Orte zu Zeiten, dazu wann welche Hand und welcher Fuß wo hält.
//! Der Plan entsteht aus der ertasteten Geometrie, die Animation liefert nur die Haltung dazwischen.
use super::{
    Go,
    ctx::{Ctx, Me, dir_of, stand, wrap},
    ledge::Lip,
    limb::{Limbs, moved},
    pick::Take,
    rope::Swing,
    rungs::Rungs,
};
use crate::{
    anim::{Grip, Rock},
    phys::Moved,
};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub t: f32,
    pub pos: Vec3,
    /// Grad nach vorn geneigt
    pub lean: f32,
}
/// Ein Glied greift zu (`Some`) oder lässt los
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub t: f32,
    pub limb: usize,
    pub to: Option<(Grip, u32)>,
    pub time: f32,
    /// So weit schwingt es dabei nach außen
    pub hop: f32,
    /// Hat begonnen oder ist überholt
    pub done: bool,
}
/// Womit es danach weitergeht
#[derive(Clone, Debug)]
pub enum Then {
    /// Steht auf dem Boden und läuft mit dieser Geschwindigkeit weiter
    Walk(Vec3),
    Fall(Vec3),
    Hang(Lip),
    /// An dieser Leiter, so hoch
    Ladder(u32, f32),
    /// An diesem Seil, so viele Meter unter seinem Anfang
    Rope(u32, f32),
}
#[derive(Clone, Debug)]
pub struct Way {
    pub name: &'static str,
    pub clip: &'static str,
    pub stops: Vec<Stop>,
    pub reaches: Vec<Reach>,
    pub yaw: [f32; 2],
    pub then: Then,
    pub t: f32,
    /// Beginnt mit dieser Geschwindigkeit
    pub start: Vec3,
    /// Bewegliches Ding, über das der Weg führt
    pub on: u32,
    /// Fels, in dem unterwegs kein Knie steckt
    pub rock: Option<Rock>,
    /// Ab dieser Zeit ist es dieser
    pub next: Option<(f32, Rock)>,
    /// Boden, unter den kein Fuß gerät
    pub floor: f32,
    /// Größe der Figur, die ihn geht
    pub size: f32,
    /// Statt der eingebauten Haltungen
    pub take: Option<Take>,
}
impl Way {
    pub fn new(name: &'static str, clip: &'static str, me: &Me, face: f32, then: Then) -> Self {
        let first = Stop { t: 0.0, pos: me.pos, lean: 0.0 };
        Self {
            name,
            clip,
            stops: vec![first],
            reaches: vec![],
            yaw: [me.yaw, face],
            then,
            t: 0.0,
            start: me.vel,
            on: 0,
            rock: None,
            next: None,
            floor: if me.grounded { me.pos.y } else { f32::MIN },
            size: me.s,
            take: None,
        }
    }
    /// Nach `dt` weiteren Sekunden hier sein
    pub fn to(mut self, dt: f32, pos: Vec3, lean: f32) -> Self {
        self.stops.push(Stop { t: self.len() + dt.max(0.03), pos, lean });
        self
    }
    pub fn grab(mut self, t: f32, limb: usize, to: Grip, on: u32, time: f32) -> Self {
        self.reaches.push(Reach { t, limb, to: Some((to, on)), time, hop: 0.03, done: false });
        self
    }
    /// Ein Fuß tritt auf die Kante und schwingt um sie herum statt hindurch
    pub fn tread(mut self, t: f32, limb: usize, to: Grip, on: u32, time: f32) -> Self {
        self.reaches.push(Reach { t, limb, to: Some((to, on)), time, hop: 0.26, done: false });
        self
    }
    pub fn drop(mut self, t: f32, limb: usize, time: f32) -> Self {
        self.reaches.push(Reach { t, limb, to: None, time, hop: 0.0, done: false });
        self
    }
    /// `k`-mal so lange brauchen
    pub fn stretch(&mut self, k: f32) {
        self.stops.iter_mut().for_each(|s| s.t *= k);
        self.reaches.iter_mut().for_each(|r| (r.t, r.time) = (r.t * k, r.time * k));
        self.next.iter_mut().for_each(|n| n.0 *= k);
    }
    pub fn len(&self) -> f32 {
        self.stops.last().unwrap().t
    }
    /// Tempo am Punkt `k`: Mittel der beiden Strecken daran, so knickt der Weg nirgends
    fn tempo(&self, k: usize) -> Vec3 {
        let s = &self.stops;
        let v = |a: usize| (s[a + 1].pos - s[a].pos) / (s[a + 1].t - s[a].t);
        match k {
            0 => self.start.clamp_length_max(v(0).length() * 2.0),
            k if k + 1 == s.len() => match self.then {
                Then::Walk(v) | Then::Fall(v) => v,
                Then::Hang(_) | Then::Ladder(..) | Then::Rope(..) => Vec3::ZERO,
            },
            k => {
                let (a, b) = (v(k - 1), v(k));
                let (x, y) = (s[k].t - s[k - 1].t, s[k + 1].t - s[k].t);
                (a * y + b * x) / (x + y)
            }
        }
    }
    /// Ort und Neigung zur Zeit `t` (kubischer Hermite-Spline)
    pub fn at(&self, t: f32) -> (Vec3, f32) {
        let s = &self.stops;
        let k = s.iter().rposition(|s| s.t <= t).unwrap_or(0).min(s.len() - 2);
        let (a, b) = (&s[k], &s[k + 1]);
        let len = b.t - a.t;
        let x = ((t - a.t) / len).clamp(0.0, 1.0);
        let (x2, x3) = (x * x, x * x * x);
        let pos = a.pos * (2.0 * x3 - 3.0 * x2 + 1.0)
            + b.pos * (3.0 * x2 - 2.0 * x3)
            + (self.tempo(k) * (x3 - 2.0 * x2 + x) + self.tempo(k + 1) * (x3 - x2)) * len;
        (pos, a.lean + (b.lean - a.lean) * super::ctx::smooth(x))
    }
    /// Das Ding, über das der Weg führt, ist umgezogen
    fn ride(&mut self, m: &Moved) {
        self.stops.iter_mut().for_each(|s| s.pos = m.carry(s.pos));
        self.reaches.iter_mut().for_each(|r| r.to = r.to.map(|(g, id)| (moved(&g, m), id)));
        self.yaw = self.yaw.map(|y| y + m.turn());
        for r in self.rock.iter_mut().chain(self.next.iter_mut().map(|n| &mut n.1)) {
            let to = m.carry(r.p);
            (r.top, r.n, r.p) = (r.top + to.y - r.p.y, m.spin() * r.n, to);
        }
        if let Then::Hang(l) = &mut self.then {
            *l = l.moved(m);
        }
    }
    /// Ein Bild weiter. `Some`, wenn der Weg zu Ende ist
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, cx: &Ctx) -> (Quat, Option<Then>) {
        if let Some(m) = cx.carry(self.on) {
            self.ride(&m);
        }
        self.t = (self.t + cx.dt).min(self.len());
        if let Some((_, r)) = self.next.take_if(|n| self.t >= n.0) {
            self.rock = Some(r);
        }
        self.grip(me, limbs, cx);
        let (pos, lean) = self.at(self.t);
        let done = self.t >= self.len();
        me.vel = match self.then {
            Then::Walk(v) | Then::Fall(v) if done => v,
            _ if done => Vec3::ZERO,
            _ => (pos - me.pos) / cx.dt,
        };
        me.pos = pos;
        limbs.strain(me);
        let k = super::ctx::smooth(self.t / (self.len() * 0.6));
        me.yaw = self.yaw[0] + wrap(self.yaw[1] - self.yaw[0]) * k;
        let body = stand(dir_of(me.yaw), Vec3::Y) * Quat::from_rotation_x(-lean.to_radians());
        (body, done.then(|| self.then.clone()))
    }
    /// Was an der Reihe ist, greift zu, sobald es heranreicht, und lässt los, bevor es zu weit wird
    fn grip(&mut self, me: &Me, limbs: &mut Limbs, cx: &Ctx) {
        for k in 0..self.reaches.len() {
            let r = self.reaches[k];
            if r.done || r.t > self.t {
                continue;
            }
            let later = self.reaches.iter().any(|q| q.limb == r.limb && q.t > r.t && q.t <= self.t);
            match r.to {
                _ if later => {}
                Some((g, _)) if !Limbs::can(r.limb, &g, me, 0.10) => continue,
                Some((g, on)) => limbs.0[r.limb].reach(g, on, r.time, r.hop * cx.s),
                None => limbs.0[r.limb].free(r.time),
            }
            self.reaches[k].done = true;
        }
    }
    /// Kommt der Rumpf unterwegs durch? Geprüft mit einer schlanken Kugel in Hüfthöhe über dem Weg.
    pub fn clear(&self, cx: &Ctx, from: f32) -> bool {
        let n = ((self.len() - from) / 0.06).ceil() as usize;
        (0..=n).all(|k| {
            let t = from + (self.len() - from) * k as f32 / n as f32;
            cx.feel.free(self.at(t).0 + Vec3::Y * 1.05 * cx.s, 0.14 * cx.s)
        })
    }
}
/// Hände auf einer Kante: Finger oben, Handfläche an der Wand
pub fn edge_grip(l: &Lip) -> Grip {
    Grip { at: l.p - Vec3::Y * 0.004, out: l.n, up: Vec3::Y, bend: 84.0, round: 0.0, w: 1.0 }
}
/// Hand flach auf einer Fläche, `ahead` = wohin die Finger zeigen
pub fn flat_grip(p: Vec3, normal: Vec3, ahead: Vec3) -> Grip {
    Grip { at: p, out: normal, up: ahead, bend: 6.0, round: 0.0, w: 1.0 }
}
/// Fuß auf einer Trittfläche, Zehen gegen `-out`
pub fn sole_grip(p: Vec3, normal: Vec3, out: Vec3) -> Grip {
    Grip { at: p, out, up: normal, bend: 0.0, round: 0.0, w: 1.0 }
}
impl Then {
    pub fn go(self, me: &Me, cx: &Ctx) -> Go {
        match self {
            Then::Walk(v) => Go::Walk(v),
            Then::Fall(v) => Go::Fall(v),
            Then::Hang(l) => Go::Hang(l),
            Then::Ladder(id, h) => Rungs::at(id, h, cx).map_or(Go::Fall(me.vel), Go::Ladder),
            Then::Rope(id, at) => Swing::hold(id, at, me, cx).map_or(Go::Fall(me.vel), Go::Rope),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traverse::probe::{boxes, with};
    #[test]
    fn ways_are_smooth_and_end_where_planned() {
        with(&boxes("weg", &[]), |cx, me| {
            let mut me = me.clone();
            me.vel = Vec3::NEG_Z * 3.0;
            let end = me.pos + Vec3::new(0.0, 1.0, -2.0);
            let mut w = Way::new("vault", "", &me, 90.0, Then::Walk(Vec3::NEG_Z * 3.0))
                .to(0.3, me.pos + Vec3::new(0.0, 0.8, -1.0), 20.0)
                .to(0.4, end, 0.0);
            let (mut limbs, mut old) = (Limbs::default(), me.vel);
            for _ in 0..100 {
                let (_, then) = w.run(&mut me, &mut limbs, cx);
                assert!(me.vel.distance(old) < 1.6, "{} → {}", old, me.vel);
                old = me.vel;
                if then.is_some() {
                    break;
                }
            }
            assert!(me.pos.distance(end) < 1e-3 && (me.yaw - 90.0).abs() < 1e-3);
        });
    }
}
