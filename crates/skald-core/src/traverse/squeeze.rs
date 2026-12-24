//! Enge Spalten: seitwärts hindurch, die Brust zur einen Wand, die Hände an ihr.
use super::{
    Ask, Go,
    ctx::{Ctx, Me, damp, level, yaw_of},
    limb::Limbs,
};
use crate::{
    anim::{Grip, Rock},
    phys::Blob,
};
use glam::Vec3;

/// So eng darf es sein, und ab hier geht sie wieder normal
const TIGHT: f32 = 0.36;
const WIDE: f32 = 0.74;
const PACE: f32 = 0.75;

#[derive(Clone, Debug)]
pub struct Squeeze {
    /// Längs durch die Spalte
    pub(super) dir: Vec3,
    /// Von der Wand vor der Brust weg
    pub(super) n: Vec3,
    pub(super) v: f32,
    pub(super) t: f32,
    /// Wand vor den Knien
    pub(super) front: Option<Vec3>,
    /// Sekunden, seit es weit genug ist
    pub(super) wide: f32,
}
/// Spalte an einer Stelle: Mitte zwischen den Wänden, Breite, Normale der linken Wand
struct Gap {
    mid: Vec3,
    width: f32,
    n: Vec3,
}
impl Ctx<'_> {
    fn gap(&self, at: Vec3, dir: Vec3) -> Option<Gap> {
        let s = self.s;
        let r = dir.cross(Vec3::Y);
        let mut best: Option<Gap> = None;
        // Die engste Stelle zwischen Knie und Schulter zählt
        for y in [0.55, 1.0, 1.4] {
            let q = at + Vec3::Y * y * s;
            let a = self.feel.ray(q, -r, 0.75 * s)?;
            let b = self.feel.ray(q, r, 0.75 * s)?;
            let width = a.dist + b.dist;
            if best.as_ref().is_none_or(|g| width < g.width) {
                let mid = at + r * (b.dist - a.dist) * 0.5;
                let n = (level(a.normal) - level(b.normal)).normalize_or(r);
                best = Some(Gap { mid, width, n });
            }
        }
        best
    }
}

impl Squeeze {
    pub fn dir(&self) -> Vec3 {
        self.dir
    }
    pub fn rock(&self) -> Option<Rock> {
        self.front.map(|p| Rock { p, n: self.n, top: 1e9, deep: 9.0 })
    }
    pub fn find(me: &Me, dir: Vec3, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        // Nur wo der volle Leib anstößt und dahinter doch Platz ist
        let ahead = me.pos + dir * 0.42 * s;
        if cx.fits(&me.build, ahead + Vec3::Y * 0.02) {
            return None;
        }
        // Ein wenig zur Seite tasten, die Spalte liegt selten genau in der Mitte
        let r = dir.cross(Vec3::Y);
        let g = [0.0, 0.12, -0.12, 0.24, -0.24].into_iter().find_map(|x| {
            let q = ahead + r * x * s + dir * 0.12 * s;
            cx.gap(q, dir).filter(|g| (TIGHT * s..WIDE * s).contains(&g.width))
        })?;
        let slim = Blob { half: Vec3::Y * 0.7 * s, radius: 0.13 * s };
        if !cx.feel.holds(&slim, g.mid + Vec3::Y * 0.98 * s) {
            return None;
        }
        let along = Vec3::Y.cross(g.n);
        let along = if along.dot(dir) < 0.0 { -along } else { along };
        (along.dot(dir) > 0.8).then_some(Self { dir: along, n: g.n, v: 0.0, t: 0.0, front: None, wide: 0.0 })
    }
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, ask: &Ask, cx: &Ctx) -> Option<Go> {
        let (s, dt) = (cx.s, cx.dt);
        self.t += dt;
        // Erst seitwärts drehen, dann hinein
        let turn = super::ctx::wrap(yaw_of(-self.n) - me.yaw);
        let want = ask.way().dot(self.dir) * PACE * s * (1.3 - turn.abs() / 50.0).clamp(0.0, 1.0);
        self.v += (want - self.v) * damp(8.0, dt);
        let slim = Blob { half: Vec3::Y * 0.7 * s, radius: 0.12 * s };
        let up = Vec3::Y * 0.98 * s;
        let mut side = Vec3::ZERO;
        let gap = cx.gap(me.pos, self.dir).filter(|g| g.width < 1.2 * s);
        if let Some(g) = &gap {
            let n = if g.n.dot(self.n) < 0.0 { -g.n } else { g.n };
            self.n = self.n.lerp(n, damp(8.0, dt)).normalize_or(n);
            let along = Vec3::Y.cross(self.n);
            self.dir = if along.dot(self.dir) < 0.0 { -along } else { along };
            self.front = Some(g.mid - self.n * g.width * 0.5);
            // Beim Hineindrehen kommt noch ein Knie nach vorn, dafür lehnt sie sich kurz an die Wand im Rücken
            let back = 0.05 * s * (1.4 - self.t).clamp(0.0, 1.0);
            side = (g.mid + self.n * back - me.pos) * damp(9.0, dt);
        }
        // Noch vor dem Eingang: die Knie weichen schon der Wand aus, die gleich kommt
        if gap.is_none()
            && let Some(g) = cx.gap(me.pos + self.dir * 0.4 * s, self.dir).filter(|g| g.width < 1.2 * s)
        {
            self.front = Some(g.mid - self.n * g.width * 0.5);
        }
        let old = me.pos;
        let (to, _) = cx.feel.drift(&slim, me.pos + up, self.dir * self.v * dt + side);
        me.pos = to - up;
        // Der Boden trägt, Stufen bis zum Knie
        if let Some((p, _)) = cx.floor(me.pos + Vec3::Y * 0.45 * s, 1.0 * s) {
            me.pos.y += (p.y - me.pos.y) * damp(22.0, dt);
        } else {
            return Some(Go::Fall(self.dir * self.v));
        }
        me.vel = level(me.pos - old) / dt;
        me.yaw += turn * damp(12.0, dt);
        self.hands(me, limbs, cx);
        limbs.strain(me);
        // Auch vor ihr muss es weit sein, sonst steht sie erst am Eingang
        let ahead = self.dir * if self.v < 0.0 { -0.5 } else { 0.5 } * s;
        let wide = |g: Option<Gap>| g.is_none_or(|g| g.width > WIDE * s);
        let free = wide(gap) && wide(cx.gap(me.pos + ahead, self.dir)) && cx.fits(&me.build, me.pos + Vec3::Y * 0.02);
        self.wide = if free { self.wide + dt } else { 0.0 };
        (self.wide > 0.06 && self.t > 0.25).then(|| Go::Walk(self.dir * self.v))
    }
    fn hands(&self, me: &Me, limbs: &mut Limbs, cx: &Ctx) {
        let s = cx.s;
        let r = Vec3::Y.cross(self.n);
        for k in [0, 1] {
            let x = if k == 0 { -0.36 } else { 0.36 };
            let want = me.pos + (r * (x + self.v / s * 0.16) + Vec3::Y * if k == 0 { 1.22 } else { 1.34 }) * s;
            let l = &limbs.0[k];
            let off = (l.goal().at - want).reject_from(self.n).length();
            if (l.goal().w < 0.5 || off > 0.24 * s)
                && limbs.may(k)
                && let Some(h) = cx.feel.ray(want, -self.n, 0.6 * s)
            {
                let up = (Vec3::Y + r * x * 1.2).normalize();
                let g = Grip { at: h.pos + h.normal * 0.004, out: h.normal, up, bend: 5.0, round: 0.0, w: 1.0 };
                limbs.0[k].reach(g, h.entity, 0.24, 0.05 * s);
            }
        }
    }
}
