//! An einer Kante hängen: seitlich weitergreifen, auch um Ecken, hinaufziehen, zur nächsten Kante springen, loslassen.
use super::{
    Ask, Go,
    ctx::{Ctx, Me, damp, stand},
    ledge::Lip,
    limb::{FOOT, Limbs},
    way::edge_grip,
};
use crate::phys::Blob;
use glam::{Quat, Vec3};

/// Tempo entlang der Kante, m/s
const PACE: f32 = 1.05;
/// Halber Abstand der Hände
const HANDS: f32 = 0.22;

/// Wo der Körper unter einer Kante hängt. `braced`: die Füße stehen an der Wand
fn hang_spot(l: &Lip, s: f32, braced: bool) -> Vec3 {
    let (out, down) = if braced { (0.35, 1.84) } else { (0.17, 2.00) };
    l.p + (l.n * out - Vec3::Y * down) * s
}

#[derive(Clone, Debug)]
pub struct Hang {
    pub lip: Lip,
    pub braced: bool,
    /// Tempo zur Seite
    pub(super) v: f32,
    face: Vec3,
    /// Kante, an der jede Hand gerade ist
    pub side: [Lip; 2],
    pub t: f32,
    /// So lange zeigt der Stick schon nach oben
    up: f32,
    /// So lange ist unter ihren Händen schon keine Kante mehr
    lost: f32,
}
impl Ctx<'_> {
    /// Gibt es unter der Kante eine Wand für die Füße?
    pub fn braced(&self, l: &Lip) -> bool {
        [1.0, 1.45].iter().all(|d| self.wall_foot(l.p - Vec3::Y * d * self.s, l.n, 0.3).is_some())
    }
    /// Dasselbe an echtem Fels: wölbt er sich unter der Kante vor, bleibt der Bauch davor
    pub fn hang_at(&self, l: &Lip, braced: bool) -> Vec3 {
        let (s, r) = (self.s, l.right());
        let (hips, slack) = if braced { (0.88, 0.20) } else { (1.04, 0.03) };
        let mut bulge = 0.0_f32;
        for (x, y) in [(0.0, -0.28), (-0.12, -0.10), (0.12, -0.10), (-0.12, 0.10), (0.12, 0.10)] {
            let from = l.p + (l.n * 0.8 + r * x - Vec3::Y * (hips + y)) * s;
            if let Some(h) = self.feel.ray(from, -l.n, 0.8 * s) {
                bulge = bulge.max(0.8 - h.dist / s);
            }
        }
        hang_spot(l, s, braced) + l.n * (bulge - slack).clamp(0.0, 0.22) * s
    }
    /// Haben Bauch und Beine unter der Kante Platz, oder steht dort ein Absatz vor?
    pub fn dangles(&self, l: &Lip) -> bool {
        let legs = Blob { half: Vec3::Y * 0.42 * self.s, radius: 0.15 * self.s };
        self.feel.holds(&legs, l.p + (l.n * 0.33 - Vec3::Y * 1.25) * self.s)
    }
}
impl Hang {
    pub fn new(lip: Lip) -> Self {
        Self { lip, braced: true, v: 0.0, face: -lip.n, side: [lip; 2], t: 0.0, up: 0.0, lost: 0.0 }
    }
    /// `steer`: x nach rechts entlang der Wand, y nach oben
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, ask: &Ask, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        if let Some(m) = cx.carry(self.lip.id) {
            (self.lip, self.side) = (self.lip.moved(&m), self.side.map(|l| l.moved(&m)));
            me.pos = m.carry(me.pos);
            self.face = m.spin() * self.face;
        }
        self.braced = cx.braced(&self.lip);
        self.t += dt;
        let x = ask.side(self.lip.right());
        self.shift(x, me, limbs, cx);
        // Der Körper folgt den Händen wie an einer Feder und pendelt dabei
        let goal = cx.hang_at(&self.lip, self.braced) + self.lip.right() * limbs_lag(limbs, &self.lip) * 0.35;
        let k = if self.braced { 15.0 } else { 9.0 };
        let v = me.vel + ((goal - me.pos) * k * k - me.vel * k * if self.braced { 1.9 } else { 1.5 }) * dt;
        me.vel = v.clamp_length_max(4.5 * s);
        me.pos += me.vel * dt;
        self.face = self.face.lerp(-self.lip.n, damp(9.0, dt)).normalize_or(-self.lip.n);
        me.yaw = super::ctx::yaw_of(self.face);
        let holds = self.hands(me, limbs, cx, x) || self.edge(cx);
        self.lost = if holds { 0.0 } else { self.lost + dt };
        self.feet(me, limbs, cx);
        limbs.strain(me);
        // Freies Hängen: die Beine schwingen gegen die Bewegung
        let tilt = if self.braced { 0.05 } else { 0.11 };
        let lag = (me.vel / s).clamp_length_max(2.0) * tilt;
        let body = stand(self.face, Vec3::Y + lag);
        if self.lost > 0.15 {
            return (body, Some(Go::Fall(Vec3::ZERO)));
        }
        (body, self.leave(me, ask, cx))
    }
    /// Gibt es ihre Kante noch? Sie kann zerbrechen, wegklappen oder verschwinden
    fn edge(&self, cx: &Ctx) -> bool {
        let s = cx.s;
        cx.crown(self.lip.p - Vec3::Y * 0.05 * s, self.lip.n, 0.2 * s, 0.2 * s).is_some()
    }
    /// Die Mitte an der Kante entlangschieben
    fn shift(&mut self, x: f32, me: &Me, limbs: &Limbs, cx: &Ctx) {
        let s = cx.s;
        self.v += (x * PACE * s - self.v) * damp(8.0, cx.dt);
        if self.v.abs() < 0.02 {
            return;
        }
        let d = self.v * cx.dt * limbs.brake(2, self.lip.right() * self.v, me);
        // Beide Hände brauchen auch am neuen Ort Halt, und zurückbleiben darf keine zu weit
        let way = self.v.signum();
        let ahead = [HANDS, HANDS + 0.16].iter().find_map(|h| cx.grope(&self.lip, d + way * h * s));
        let along = self.lip.right() * way;
        let behind = limbs.0[..2].iter().any(|l| (self.lip.p - l.goal().at).dot(along) > 0.44 * s);
        match cx.grope(&self.lip, d).filter(|_| ahead.is_some() && !behind) {
            Some(l) => self.lip = l,
            None => self.v = 0.0,
        }
    }
    /// `false`: Keine der beiden Hände findet eine Stelle
    fn hands(&mut self, me: &Me, limbs: &mut Limbs, cx: &Ctx, x: f32) -> bool {
        let (s, mut some) = (cx.s, false);
        // Die Hand, die weiter weg ist, kommt zuerst dran
        let far = |k: usize| (limbs.0[k].goal().at - self.side[k].p).length_squared();
        let order = if far(0) > far(1) { [0, 1] } else { [1, 0] };
        for k in order {
            let side = if k == 0 { -HANDS } else { HANDS };
            let Some(want) = cx.grope(&self.lip, side * s) else { continue };
            (self.side[k], some) = (want, true);
            let l = &limbs.0[k];
            if l.goal().w < 0.5 {
                limbs.0[k].reach(edge_grip(&want), want.id, 0.10, 0.0);
                continue;
            }
            let off = l.goal().at.distance(want.p);
            // Die vordere Hand greift voraus, die hintere holt nach
            let first = (x > 0.0) == (k == 1);
            let lead = if x.abs() < 0.1 {
                0.0
            } else if first {
                0.20
            } else {
                0.05
            };
            let due = off > if x.abs() < 0.1 { 0.07 } else { 0.12 } * s || (!first && x != 0.0 && limbs.long(k, me));
            if due
                && limbs.may(k)
                && let Some(to) = cx.grope(&self.lip, (side + lead * x.signum()) * s)
                && to.p.distance(l.goal().at) > 0.05 * s
            {
                limbs.0[k].reach(edge_grip(&to), to.id, 0.17, 0.045 * s);
            }
        }
        some
    }
    fn feet(&mut self, me: &Me, limbs: &mut Limbs, cx: &Ctx) {
        let (s, r) = (cx.s, self.lip.right());
        for k in [0, 1] {
            let side = if k == 0 { -0.13 } else { 0.13 };
            let low = if k == 0 { 1.52 } else { 1.40 };
            let want = self.lip.p + r * (side + self.v / s * 0.08) * s - Vec3::Y * low * s;
            let l = &limbs.0[FOOT + k];
            let far = level_gap(l.goal().at, want) > 0.15 * s || l.goal().w < 0.5 || limbs.long(FOOT + k, me);
            if !self.braced {
                limbs.0[FOOT + k].free(0.3);
            } else if far
                && limbs.may(FOOT + k)
                && let Some((g, on)) = cx.wall_foot(want, self.lip.n, 0.3)
            {
                limbs.0[FOOT + k].reach(g, on, 0.2, 0.06 * s);
            }
        }
    }
    fn leave(&mut self, me: &Me, ask: &Ask, cx: &Ctx) -> Option<Go> {
        let s = cx.s;
        if ask.drop {
            return Some(match self.lower(cx) {
                Some(l) => Go::Way(Box::new(cx.leap(me, &l, "drop_to"))),
                None => Go::Fall(self.lip.n * 0.6 * s),
            });
        }
        if self.t < 0.25 {
            return None;
        }
        if ask.jump {
            if let Some(l) = self.search(me, ask, cx) {
                return Some(Go::Way(Box::new(cx.leap(me, &l, "leap"))));
            }
            if ask.y < -0.3 || ask.away(self.lip.n) {
                return Some(Go::Jump(self.lip.n * 4.2 * s + Vec3::Y * 4.0 * s));
            }
        }
        self.up = if ask.y > 0.5 { self.up + cx.dt } else { 0.0 };
        if self.up > 0.12 || ask.jump {
            let sh = cx.shelf(me, &self.lip);
            if let Some(room) = sh.room {
                let w = cx.mantle(me, &self.lip, room, "climb_up");
                if w.clear(cx, 0.3) {
                    return Some(Go::Way(Box::new(w)));
                }
            } else if let Some(w) = cx.scale(me, &self.lip) {
                return Some(Go::Way(Box::new(w)));
            }
            if self.up > 0.12
                && let Some(l) = self.search(me, ask, cx)
                && l.p.y - self.lip.p.y < 0.75 * s
            {
                return Some(Go::Way(Box::new(cx.leap(me, &l, "reach_up"))));
            }
        }
        None
    }
    /// Nächste Kante tiefer an derselben Wand
    fn lower(&self, cx: &Ctx) -> Option<Lip> {
        let s = cx.s;
        let base = self.lip.p + self.lip.n * 0.35 * s - Vec3::Y * 2.7 * s;
        cx.lips(base, -self.lip.n, 0.0, 2.3 * s, 0.8 * s).into_iter().rfind(|l| cx.dangles(l))
    }
    /// Eine Kante in Richtung des Sticks, die beste zuerst: möglichst genau in der Richtung und nicht zu weit
    fn search(&self, me: &Me, ask: &Ask, cx: &Ctx) -> Option<Lip> {
        let (s, r) = (cx.s, self.lip.right());
        if ask.away(self.lip.n) {
            return self.behind(me, cx);
        }
        let x = ask.side(r);
        let want = Vec3::new(x, ask.y, 0.0).normalize_or(Vec3::Y);
        let mut best: Option<(f32, Lip)> = None;
        for col in -4..=4 {
            let dx = col as f32 * 0.42;
            let base = self.lip.p + r * dx * s + self.lip.n * 0.45 * s - Vec3::Y * 1.0 * s;
            // Dorthin muss die Figur auch kommen
            if col != 0 && cx.feel.ray(self.lip.p + self.lip.n * 0.45 * s - Vec3::Y * s, r * dx, dx.abs() * s).is_some()
            {
                continue;
            }
            for l in cx.lips(base, -self.lip.n, 0.0, 2.55 * s, 1.1 * s) {
                let to = Vec3::new(dx, (l.p.y - self.lip.p.y) / s, 0.0);
                let len = to.length();
                if len < 0.28 || len > 1.9 || to.dot(want) < 0.72 * len {
                    continue;
                }
                if !cx.dangles(&l) {
                    continue;
                }
                let cost = len + 1.6 * (1.0 - to.dot(want) / len);
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, l));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Kante an der Wand im Rücken
    fn behind(&self, me: &Me, cx: &Ctx) -> Option<Lip> {
        let s = cx.s;
        let base = me.pos + self.lip.n * 0.2 * s;
        let l = cx.lips(base, self.lip.n, 0.6 * s, 2.4 * s, 3.6 * s);
        l.into_iter().rfind(|l| l.n.dot(self.lip.n) < -0.7 && cx.dangles(l))
    }
}
/// So weit sind die Hände der Mitte voraus oder zurück
fn limbs_lag(limbs: &Limbs, l: &Lip) -> f32 {
    let mid = (limbs.0[0].grip.at + limbs.0[1].grip.at) * 0.5;
    if limbs.0[0].grip.w < 0.5 || limbs.0[1].grip.w < 0.5 { 0.0 } else { (mid - l.p).dot(l.right()).clamp(-0.2, 0.2) }
}
fn level_gap(a: Vec3, b: Vec3) -> f32 {
    super::ctx::level(a - b).length().max((a.y - b.y).abs() - 0.2)
}
