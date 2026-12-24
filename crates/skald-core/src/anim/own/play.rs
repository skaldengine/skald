//! Was von den Aufnahmen gerade zu sehen ist: im Stehen die Grundhaltung, beim Laufen die Gangart zum Tempo, darüber
//! die Ebenen aus `e:play`. Alles legt sich Knochen für Knochen über die errechnete Haltung. Wo eine Aufnahme fehlt,
//! bleibt also stehen, was ohne sie gälte.
use super::{Own, Pace, Place, fit::Buf, moment, within};
use crate::{
    anim::{
        animator::{Animator, Footfall, Input},
        clip::Clip,
        math::{damp, mix, smooth},
        rig::Rig,
    },
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::sync::Arc;

/// Sekunden, in denen eine Gangart in die andere übergeht
const FADE: f32 = 0.28;

/// Was für dieses Bild gilt
pub(in crate::anim) struct Stage<'a> {
    pub rig: &'a Rig,
    pub i: &'a Input,
    pub dt: f32,
    pub ry: Quat,
    /// Knochen, die schon feststehen, etwa auf einer Linie. Leer: keiner
    pub fixed: &'a [bool],
}
#[derive(Clone, Default)]
pub(in crate::anim) struct Player {
    own: Option<Arc<Own>>,
    /// Anteile: errechnete Haltung, Grundhaltung, dann jede Gangart. Zusammen sind sie nicht immer 1
    w: Vec<f32>,
    /// Welcher davon gerade wächst
    pub(super) now: usize,
    /// Letzte Gangart und die Stelle in ihrer Runde, 0..1. Alle Gangarten teilen sie
    gait: usize,
    phase: f32,
    /// Neigung nach vorne und zur Seite, Höhe der Mitte über der Figur
    slope: Vec3,
    buf: Buf,
    calc: Vec<Place>,
    mix: Vec<Place>,
}
impl Player {
    pub fn set(&mut self, own: Option<Arc<Own>>) {
        *self = Self { own, ..Self::default() };
    }
    /// Weg einer Aufnahme in Metern der Figur, wenn sie zu ihr gehört
    pub fn way(&self, c: &Clip, v: Vec3) -> Vec3 {
        let fit = self.own.as_ref().and_then(|o| o.fit(c.bones.as_ref()?));
        fit.map_or(v, |f| f.way(v))
    }
    /// Womit sie sich gerade bewegt: 0 gerechnet, 1 Grundhaltung, ab 2 eine Gangart
    fn choose(&self, own: &Own, base: &Clip, speed: f32, air: bool) -> usize {
        let still = base.bones.is_some() as usize;
        // Eine andere Aufnahme als die übliche hat jemand gewollt: schwimmen, fliegen, liegen
        if still == 1 && base.name != own.idle {
            return 1;
        }
        if air {
            return 0;
        }
        let s = |k: usize| own.paces[k].speed;
        if own.paces.is_empty() {
            return if speed > 0.05 { 0 } else { still };
        }
        let goes = self.now > 1;
        if speed < s(0) * if goes { 0.06 } else { 0.10 } {
            return still;
        }
        let mut k = 0;
        // Gewechselt wird in der Mitte zwischen zwei Tempi, zurück etwas später als hin
        while k + 1 < own.paces.len() && speed > (s(k) * s(k + 1)).sqrt() * if self.now > k + 2 { 0.93 } else { 1.07 } {
            k += 1;
        }
        k + 2
    }
    /// Anteile und Takt weiter. Zurück kommt, wo die Runde war und um wie viel sie weiterging
    fn step(&mut self, own: &Own, want: usize, speed: f32, dt: f32, fresh: bool) -> (f32, f32) {
        let n = own.paces.len() + 2;
        if fresh || self.w.len() != n {
            self.w = (0..n).map(|k| (k == want) as u32 as f32).collect();
            self.phase = 0.0;
        } else if self.w[2..].iter().all(|w| *w <= 0.0) {
            self.phase = 0.0;
        }
        for (k, w) in self.w.iter_mut().enumerate() {
            *w = (*w + if k == want { dt } else { -dt } / FADE).clamp(0.0, 1.0);
        }
        self.now = want;
        if want > 1 {
            self.gait = want - 2;
        }
        let Some(p) = own.paces.get(self.gait) else { return (0.0, 0.0) };
        let from = self.phase;
        let by = speed * dt / (p.speed * p.clip.len);
        self.phase = (from + by).rem_euclid(1.0);
        (from, by)
    }
}
fn blend(a: &mut Place, b: Place, w: f32) {
    *a = if w >= 1.0 { b } else { (a.0.slerp(b.0, w), a.1.lerp(b.1, w)) };
}
impl Own {
    /// Eine Aufnahme mit dem Anteil `w` über `out` legen, jeder Knochen von seinen Eltern aus gesehen
    fn lay(&self, rig: &Rig, c: &Clip, t: f32, w: f32, buf: &mut Buf, out: &mut [Place]) {
        let Some((b, fit)) = c.bones.as_ref().and_then(|b| Some((b, self.fit(b)?))) else { return };
        fit.figure(rig, b, moment(c, t), buf);
        for (k, o) in out.iter_mut().enumerate() {
            if fit.leads(k) && (!c.upper || self.front[k]) {
                let up = usize::try_from(rig.parent[k]).map_or((Quat::IDENTITY, Vec3::ZERO), |p| buf.fig[p]);
                blend(o, within(up, buf.fig[k]), w);
            }
        }
    }
}

impl Animator {
    /// Nur diese Figur hat Aufnahmen für ihr eigenes Skelett. `None`: keine
    pub fn wear_own(&mut self, own: Option<Arc<Own>>) {
        self.own.set(own);
    }
    /// Aufnahmen über die errechneten Knochen legen
    pub(in crate::anim) fn play_own(&mut self, s: &Stage) {
        let Some(own) = self.own.own.clone() else { return };
        let mut p = std::mem::take(&mut self.own);
        self.show_own(&own, &mut p, s);
        self.own = p;
    }
    fn show_own(&mut self, own: &Own, p: &mut Player, s: &Stage) {
        let plan = s.rig.beast.as_deref();
        let speed = if plan.is_some() { self.beast.speed() } else { 0.0 };
        let air = plan.is_some() && s.i.airborne;
        let ahead = -(s.ry.inverse() * s.i.vel).z;
        let speed = if ahead < -0.5 * s.i.vel.length() { -speed } else { speed };
        let want = p.choose(own, &self.base, speed.abs(), air);
        let (from, by) = p.step(own, want, speed, s.dt, self.fresh);
        let Player { w, slope, phase, buf, calc, mix: out, .. } = p;

        // Wer an der Grundhaltung beteiligt ist: die jetzige, die vorige, und was davon keine Aufnahme hat, bleibt
        // gerechnet
        let of = |c: &Clip, w: f32| if c.bones.is_some() { w } else { 0.0 };
        let past = self.old_base.as_ref().map(|(c, w)| (&**c, smooth(*w).clamp(0.0, 1.0)));
        let fade = past.map_or(0.0, |o| o.1);
        let still = [of(&self.base, w[1] * (1.0 - fade)), past.map_or(0.0, |o| of(o.0, w[1] * fade))];
        let none = w[0] + w[1] - still[0] - still[1];
        let sum = w.iter().sum::<f32>().max(1e-6);
        let base = 1.0 - none / sum;
        // Wie viel am Ende überhaupt aus Aufnahmen kommt, und wie frei der Kopf dabei noch blicken darf
        let (mut whole, mut free, mut any) = (base, base, base > 1e-4);
        for (c, _, w) in self.playing() {
            let (w, own) = (smooth(w), c.bones.is_some());
            any |= own && w > 0.0;
            whole = if c.upper { whole } else { mix(whole, own as u32 as f32, w) };
            free *= if own || !c.upper { 1.0 - w } else { 1.0 };
        }
        let level = plan.filter(|_| !air).map_or(Vec3::ZERO, |b| self.beast.slope(b, s.i.pos.y, s.i.scale));
        *slope = slope.lerp(level, if self.fresh { 1.0 } else { damp(9.0, s.dt) });
        if !any {
            return;
        }
        // Eine Aufnahme steht auf ebenem Boden. Am Hang neigt sich mit ihr das ganze Tier
        let tilt = Quat::from_rotation_x(slope.x * whole) * Quat::from_rotation_z(slope.y * whole);
        let stand = (s.ry * tilt, s.i.pos + Vec3::Y * (slope.z * whole));
        let parent = |b: usize| usize::try_from(s.rig.parent[b]).ok();
        calc.clear();
        for b in 0..self.global.len() {
            let (q, at) = within(parent(b).map_or(stand, |p| self.global[p]), self.global[b]);
            calc.push((q, at / s.i.scale));
        }
        out.clone_from(calc);
        let mut had = none;
        let stands = [Some(&*self.base), past.map(|o| o.0)].into_iter().zip(still);
        let stands = stands.filter_map(|(c, w)| Some((c?, self.time, w)));
        let runs = own.paces.iter().zip(&w[2..]).map(|(g, w)| (&*g.clip, *phase * g.clip.len, *w));
        for (c, t, w) in stands.chain(runs).filter(|x| x.2 > 1e-4) {
            had += w;
            own.lay(s.rig, c, t, w / had, buf, out);
        }
        for (c, t, w) in self.playing() {
            if c.bones.is_some() {
                own.lay(s.rig, c, t, smooth(w), buf, out);
                continue;
            }
            // Schlüssel sind Abweichungen von Gang und Boden, also zeigt sich darunter die errechnete Haltung
            for (b, o) in out.iter_mut().enumerate().filter(|(b, _)| !c.upper || own.front[*b]) {
                blend(o, calc[b], smooth(w));
            }
        }
        let look = self.beast.gaze() * free;
        for b in 0..self.global.len() {
            if s.fixed.get(b) == Some(&true) {
                continue;
            }
            let up = parent(b).map_or(stand, |p| self.global[p]);
            let mut q = up.0 * out[b].0;
            if look != Vec3::ZERO
                && let Some((_, k)) = own.gaze.iter().find(|g| g.0 == b)
            {
                q = s.ry * quat_deg([look.x * k, look.y * k, 0.0]) * s.ry.inverse() * q;
            }
            self.global[b] = (q.normalize(), up.1 + up.0 * (out[b].1 * s.i.scale));
        }
        if whole > 0.01 {
            self.beast.let_feet_go();
        }
        let running = w[2..].iter().sum::<f32>() / sum;
        if let (Some(g), true) = (own.paces.get(p.gait), running > 0.5) {
            self.land_own(g, from, by, s);
        }
    }
    /// Die Füße einer Gangart setzen auf, wann sie es in der Aufnahme tun, nicht wann der errechnete Gang es täte
    fn land_own(&mut self, g: &Pace, from: f32, by: f32, s: &Stage) {
        self.falls.clear();
        let Some(plan) = &s.rig.beast else { return };
        for (_, k) in g.lands.iter().filter(|l| (l.0 - from).rem_euclid(1.0) < by) {
            let leg = &plan.legs[*k];
            let at = self.global[leg.foot].1 - Vec3::Y * (s.rig.bind[leg.foot].y * s.i.scale);
            let force = 0.45 + 0.6 * (g.speed / plan.paces[2]).min(1.0);
            self.falls.push(Footfall { pos: at, yaw: s.i.yaw, right: leg.right, force, on: s.i.on });
        }
    }
}
