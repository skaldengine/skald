//! Freies Klettern an einer Wand: Der Körper folgt der Fläche, Hände und Füße suchen sich echte Griffe und setzen im
//! Kreuzgang nach. Wer oben ankommt, greift die Kante.
use super::{
    Ask, Go,
    ctx::{Ctx, Me, damp, level, stand},
    holds::Plane,
    ledge::Lip,
    limb::{FOOT, Limbs},
};
use glam::{Quat, Vec3};

const PACE: f32 = 0.85;
/// Abstand der Brust von der Wand
const OFF: f32 = 0.36;
/// Höhe der Brust über dem Ort der Figur
const CHEST: f32 = 1.12;
/// Ruhelage von Händen und Füßen, von der Brust aus: rechts, hoch
const REST: [[f32; 2]; 4] = [[-0.25, 0.68], [0.25, 0.60], [-0.19, -0.80], [0.19, -0.68]];

#[derive(Clone, Debug)]
pub struct Wall {
    pub plane: Plane,
    pub id: u32,
    /// Weg in der Wand, m/s
    pub(super) v: Vec3,
    pub(super) vel: Vec3,
    /// Wohin es gehen soll, auch wenn gerade ein Glied bremst
    pub(super) go: Vec3,
    pub t: f32,
    /// Glied, das als Nächstes an der Reihe ist
    pub(super) turn: usize,
    /// Gelände zählt als Fels
    pub soil: bool,
    /// So lange ist vor ihr schon kein Fels mehr
    pub(super) lost: f32,
}
/// Kreuzgang
const ORDER: [usize; 4] = [1, 2, 0, 3];

impl Wall {
    /// Wand vor der Figur, die sich klettern lässt
    pub fn find(me: &Me, dir: Vec3, soil: bool, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        let at = me.pos + Vec3::Y * CHEST * s;
        let h = cx.feel.ray(at, dir, 0.95 * s).filter(|h| cx.rough(h.entity, soil))?;
        // Zu flach ist Boden, zu weit überhängend hält niemand
        if !(-0.45..0.72).contains(&h.normal.y) {
            return None;
        }
        let plane = cx.plane(h.pos, h.normal, soil)?;
        let (v, vel) = (Vec3::ZERO, me.vel * 0.4);
        Some(Self { plane, id: h.entity, v, go: v, vel, t: 0.0, turn: 0, soil, lost: 0.0 })
    }
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, ask: &Ask, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        if let Some(m) = cx.carry(self.id) {
            self.plane = Plane { p: m.carry(self.plane.p), n: m.spin() * self.plane.n };
            me.pos = m.carry(me.pos);
        }
        self.t += dt;
        let (r, u) = (self.plane.right(), self.plane.up());
        let x = ask.side(r);
        let want = Vec3::new(x, ask.y, 0.0).clamp_length_max(1.0);
        // Ein Zug je Griff: Während eine Hand unterwegs ist, wird der Körper langsamer
        let pull = if limbs.busy().0 > 0 { 0.72 } else { 1.15 };
        let to = (r * want.x + u * want.y * if want.y < 0.0 { 1.0 } else { 0.92 }) * PACE * pull * s;
        self.go = to;
        self.v += (to * limbs.brake(4, to, me) - self.v) * damp(9.0, dt);
        let mut next = self.advance(limbs, cx).map(|l| {
            let up = cx.shelf(me, &l).room.map(|room| cx.mantle(me, &l, room, "climb_up"));
            up.filter(|w| w.clear(cx, 0.3)).map_or(Go::Hang(l), |w| Go::Way(Box::new(w)))
        });
        let up = self.plane.up();
        let lean = up.lerp(Vec3::Y, 0.35);
        let body = stand(-self.plane.n, lean);
        let feet = self.pull_in(limbs, cx);
        let chest = self.plane.p + self.plane.n * OFF * s + feet;
        let goal = chest - (Vec3::Y * 0.96 + body * Vec3::Y * (CHEST - 0.96)) * s;
        self.vel += ((goal - me.pos) * 170.0 - self.vel * 25.0) * dt;
        me.vel = self.vel.clamp_length_max(4.0 * s);
        me.pos += me.vel * dt;
        me.yaw = super::ctx::yaw_of(level(-self.plane.n));
        self.place(me, limbs, cx);
        limbs.strain(me);
        self.lost = if cx.rocky(&self.plane, self.soil) { 0.0 } else { self.lost + dt };
        if self.lost > 0.25 {
            return (body, Some(Go::Fall(Vec3::ZERO)));
        }
        if self.t > 0.2 {
            if ask.jump && (ask.y < -0.3 || ask.away(self.plane.n)) {
                next = Some(Go::Jump(level(self.plane.n).normalize_or(Vec3::Z) * 4.2 * s + Vec3::Y * 4.2 * s));
            } else if ask.drop {
                next = Some(Go::Fall(self.plane.n * 0.5 * s));
            } else if want.y < -0.3
                && let Some((p, n)) = cx.floor(me.pos + Vec3::Y * 0.4 * s, 0.55 * s)
                && n.y > 0.7
            {
                me.pos = p;
                next = Some(Go::Walk(Vec3::ZERO));
            }
        }
        (body, next)
    }
    /// In der Wand weiter, solange es dort Fels gibt
    fn advance(&mut self, limbs: &Limbs, cx: &Ctx) -> Option<Lip> {
        let (s, d) = (cx.s, self.v * cx.dt);
        let up = self.plane.up();
        if self.v.dot(up) > 0.05 * s
            && let Some(l) = self.edge(cx)
        {
            return Some(l);
        }
        // Kein Glied zurücklassen
        let stretched = limbs.0.iter().enumerate().any(|(k, l)| {
            let rest = self.rest(k, s);
            l.goal().w > 0.5 && (l.goal().at - rest).dot(d) < 0.0 && l.goal().at.distance(rest) > 0.46 * s
        });
        if stretched || d.length_squared() < 1e-12 {
            return None;
        }
        let ahead = self.plane.p + d + self.v.normalize_or_zero() * 0.22 * s;
        let bends = cx.plane(ahead, self.plane.n, self.soil);
        match cx.plane(self.plane.p + d, self.plane.n, self.soil).filter(|_| bends.is_some()) {
            Some(p) => {
                self.plane.p = p.p;
                self.plane.n = self.plane.n.lerp(p.n, damp(8.0, cx.dt)).normalize_or(p.n);
            }
            None => self.v = Vec3::ZERO,
        }
        None
    }
    /// Eine Kante, auf die die Hände gleich greifen können
    fn edge(&self, cx: &Ctx) -> Option<Lip> {
        let s = cx.s;
        let out = level(self.plane.n).normalize_or(Vec3::Z);
        let base = self.plane.p + self.plane.n * 0.45 * s;
        let l = cx.lips(base, -out, 0.25 * s, 1.05 * s, 1.1 * s);
        l.into_iter().find(|l| {
            // Nur wo der Fels wirklich aufhört, nicht jede Leiste darin
            let over = l.p + Vec3::Y * 0.35 * s;
            cx.feel.ray(over + out * 0.1 * s, -out, 0.5 * s).is_none()
        })
    }
    fn rest(&self, k: usize, s: f32) -> Vec3 {
        self.plane.p + (self.plane.right() * REST[k][0] + self.plane.up() * REST[k][1]) * s
    }
    /// Der Körper hängt zwischen seinen Griffen: seitlich über den Füßen, die Hüfte nah an der Wand
    fn pull_in(&self, limbs: &Limbs, cx: &Ctx) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for (k, l) in limbs.0.iter().enumerate() {
            if l.goal().w > 0.5 {
                sum += (l.grip.at - self.rest(k, cx.s)) * if k < FOOT { 0.10 } else { 0.16 };
            }
        }
        (sum - self.plane.n * sum.dot(self.plane.n)).clamp_length_max(0.13 * cx.s)
    }
    fn place(&mut self, me: &Me, limbs: &mut Limbs, cx: &Ctx) {
        let s = cx.s;
        let speed = self.go.length() / s;
        let lead = self.go.normalize_or_zero() * (0.20 * s) * (speed / 0.4).min(1.0);
        for n in 0..4 {
            let k = ORDER[(self.turn + n) % 4];
            let l = &limbs.0[k];
            let off = (l.goal().at - self.rest(k, s)).length();
            let back = (l.goal().at - self.rest(k, s)).dot(self.go) < 0.0;
            let due = l.goal().w < 0.5 || off > 0.40 * s || (off > if speed > 0.1 { 0.15 } else { 0.27 } * s && back);
            if !(due || back && limbs.long(k, me)) || !limbs.may(k) {
                continue;
            }
            let time = (0.34 - 0.10 * speed).max(0.2);
            let hold = [1.0, 0.5, 0.0].into_iter().find_map(|x| {
                let g = cx.hold(self.rest(k, s) + lead * x, &self.plane, k < FOOT, self.soil);
                g.filter(|(g, _)| Limbs::can(k, g, me, 0.05))
            });
            if let Some((g, on)) = hold {
                limbs.0[k].reach(g, on, if self.t < 0.3 { 0.14 } else { time }, 0.07 * s);
                self.turn = (self.turn + n + 1) % 4;
            } else if off > 0.5 * s {
                limbs.0[k].free(0.2);
            }
        }
    }
}
