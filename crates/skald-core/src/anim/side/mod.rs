//! Nebenknochen, die Skelette aus anderen Programmen mitbringen: Verdrehknochen in Armen und Beinen, weitere Wirbel,
//! einzelne Finger, Haare und Taschen. Aufnahmen und Posen wissen nichts von ihnen, sie folgen hier der Haltung.
//! Wer keine hat, zahlt nichts.
mod fingers;
mod springs;
#[cfg(test)]
mod tests;
mod twist;

pub(super) use springs::{Springs, like};
pub(super) use twist::angle;

use super::{
    animator::{Animator, Frame},
    math::{FWD, damp, mix},
    own::Stage,
    rig::Rig,
};
use glam::{Quat, Vec3};
use skald_body::spring::{Spring, SpringDesc};

/// So locker ist eine Hand, die nichts tut
const LOOSE: f32 = 0.35;

/// Ein Nebenknochen, der sich nach der Haltung richtet
#[derive(Clone, Debug)]
pub(super) struct Helper {
    pub bone: usize,
    pub way: Way,
}
#[derive(Clone, Debug)]
pub(super) enum Way {
    /// Wirbel zwischen zwei Knochen des Rumpfs
    Between { a: usize, b: usize, t: f32 },
    /// Im Unterarm und Unterschenkel: nimmt einen Teil der Verdrehung von Hand und Fuß mit
    Along { limb: usize, end: usize, axis: Vec3, t: f32 },
    /// Im Oberarm und Oberschenkel: dreht nahe am Rumpf nicht mit
    Against { limb: usize, up: usize, axis: Vec3, t: f32 },
    /// Fingerglied: Achse in Ruhe, das wievielte Glied und wie viel es sich krümmt
    Finger { hand: usize, axis: Vec3, joint: usize, much: f32, thumb: bool, size: [f32; 3] },
}
impl Helper {
    /// Alle Nebenknochen eines Menschen, nach Knochen geordnet
    pub fn find(r: &Rig) -> Vec<Self> {
        let mut v = twist::find(r);
        v.extend(fingers::find(r));
        v.sort_by_key(|h| h.bone);
        v.dedup_by_key(|h| h.bone);
        v
    }
    /// Finger, Haare, Schmuck: Knochen, die ohne eigene Bewegung starr an einem anderen hängen, und an welchem
    pub fn tips(r: &Rig) -> Vec<(usize, usize)> {
        let turns = |b: usize| r.helpers.iter().any(|h| h.bone == b && !matches!(h.way, Way::Finger { .. }));
        let firm = |b: usize| r.loose.binary_search(&b).is_ok() && !turns(b);
        let hang = |b: usize| twist::above(r, b).find(|p| !firm(*p)).map(|p| (b, p));
        r.loose.iter().filter(|b| firm(**b)).filter_map(|b| hang(*b)).collect()
    }
    /// Drehung in der Welt. `own`: starr am Elternteil
    fn turn(&self, own: Quat, global: &[(Quat, Vec3)], fists: &Fists) -> Quat {
        match self.way {
            Way::Between { a, b, t } => global[a].0.slerp(global[b].0, t),
            Way::Along { limb, end, axis, t } => {
                let q = global[limb].0;
                q * Quat::from_axis_angle(axis, twist::angle(q.inverse() * global[end].0, axis) * t)
            }
            Way::Against { limb, up, axis, t } => {
                let q = global[limb].0;
                q * Quat::from_axis_angle(axis, -twist::angle(global[up].0.inverse() * q, axis) * t)
            }
            Way::Finger { hand, axis, joint, much, thumb, size } => {
                let (free, (w, r)) = (fingers::bend(fists.now[hand], joint, thumb) * much, fists.wrap[hand]);
                // Der Daumen legt sich über die anderen, sie liegen auf
                let a = if w > 0.0 && !thumb { mix(free, fingers::wrap(r, size, joint), w) } else { free };
                own * Quat::from_axis_angle(axis, a)
            }
        }
    }
}

/// Was eine Hand gerade umfasst
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grasp {
    /// So weit geschlossen, 1 = Faust
    Fist(f32),
    /// Etwas Rundes mit diesem Radius, Meter bei Größe 1: Die Finger legen sich darum
    Round(f32),
}
/// Wie weit die Hände geschlossen sind: 0 = gestreckt, 0,35 = locker, 1 = Faust. Links und rechts
#[derive(Clone, Copy, Debug)]
pub struct Fists {
    /// Vom Skript verlangt, geht vor
    pub own: [Option<f32>; 2],
    /// Hält das, und wie viele Bilder das noch gilt
    held: [(Option<Grasp>, u8); 2],
    /// Wie sehr die Finger um etwas Rundes liegen, 0..1, und dessen Radius
    wrap: [(f32, f32); 2],
    /// Aus der Haltung
    pub(super) pose: [f32; 2],
    now: [f32; 2],
    /// Wie sehr das Skript gerade den einen Knochen für alle Finger führt, 0..1
    led: [f32; 2],
}
impl Default for Fists {
    fn default() -> Self {
        Self {
            own: [None; 2],
            held: Default::default(),
            wrap: Default::default(),
            pose: [LOOSE; 2],
            now: [LOOSE; 2],
            led: [0.0; 2],
        }
    }
}
impl Fists {
    /// Etwas liegt in der Hand. Gilt für die nächsten Haltungen, danach wieder sagen
    pub fn hold(&mut self, k: usize, what: Grasp) {
        self.held[k] = (Some(what), 3);
    }
    /// Radius dessen, was sie gerade hält, Meter bei Größe 1
    pub(super) fn round(&self, k: usize) -> Option<f32> {
        match self.held[k] {
            (Some(Grasp::Round(r)), 1..) => Some(r),
            _ => None,
        }
    }
    /// Krümmung des einen Knochens für alle Finger um etwas mit Radius `r` bei Größe 1, Bogenmaß
    pub(super) fn around(r: f32) -> f32 {
        (fingers::shut(r) - LOOSE) * 1.2
    }
    /// Krümmung der Finger einer Haltung in Bogenmaß als Schluss der Hand
    pub(super) fn from_bend(rad: f32) -> f32 {
        (LOOSE + rad / 1.2).clamp(0.0, 1.0)
    }
    /// Krümmung der Finger, wie Aufnahmen sie kennen, Bogenmaß
    pub(super) fn bent(&self, k: usize) -> f32 {
        (self.pose[k] - LOOSE) * 1.2
    }
    fn busy(&self) -> bool {
        self.own.iter().any(Option::is_some) || self.led.iter().any(|l| *l > 0.0)
    }
    /// `u`: Größe der Figur gegen einen Menschen von 1,80 m
    fn step(&mut self, dt: f32, u: f32) {
        for k in 0..2 {
            let to = if self.own[k].is_some() { dt } else { -dt };
            self.led[k] = (self.led[k] + to / 0.15).clamp(0.0, 1.0);
            let (held, left) = &mut self.held[k];
            *left = left.saturating_sub(1);
            let held = held.filter(|_| *left > 0 && self.own[k].is_none());
            let (much, round) = match held {
                Some(Grasp::Fist(c)) => (Some(c), None),
                Some(Grasp::Round(r)) => (Some(fingers::shut(r / u.max(1e-3))), Some(r)),
                None => (self.own[k], None),
            };
            let goal = much.unwrap_or(self.pose[k]);
            self.now[k] += (goal - self.now[k]) * damp(14.0, dt);
            let (w, r) = &mut self.wrap[k];
            if let Some(to) = round {
                *r = if *w < 0.01 { to } else { *r + (to - *r) * damp(14.0, dt) };
            }
            let on = if round.is_some() { 1.0 } else { 0.0 };
            *w += (on - *w) * damp(14.0, dt);
        }
    }
}
/// Zustand der Nebenknochen einer Figur
#[derive(Clone, Debug, Default)]
pub struct Side {
    pub fists: Fists,
    /// Modell, das zuletzt in jeder Hand lag, und seine Dicke dort. Nur gemerkt, gemessen wird es außerhalb
    pub held: [(String, Option<f32>); 2],
    springs: Vec<(SpringDesc, Spring)>,
}

impl Animator {
    /// Alles, was Aufnahme und Schritt nicht bestimmen, an seine Eltern hängen
    pub(super) fn hang_rest(&mut self, f: &Frame) {
        let rig = f.rig;
        if !rig.helpers.is_empty() || self.side.fists.busy() {
            self.side.fists.step(f.dt, rig.unit());
            self.close_hands(rig);
        }
        let mut help = rig.helpers.iter().peekable();
        for &b in &rig.loose {
            self.global[b] = if rig.parent[b] < 0 {
                (f.ry, f.i.pos + f.ry * (rig.bind[b] * f.i.scale))
            } else {
                let p = rig.parent[b] as usize;
                let (q, t) = self.global[p];
                (q, t + q * f.off(b, p))
            };
            if let Some(h) = help.next_if(|h| h.bone == b) {
                self.global[b].0 = h.turn(self.global[b].0, &self.global, &self.side.fists).normalize();
            }
        }
        self.play_own(&Stage { rig, i: f.i, dt: f.dt, ry: f.ry, fixed: &[] });
        if !self.worn {
            self.swing(f);
        }
    }
    /// Einfache Hände haben einen Knochen für alle Finger. Ihn führt hier nur, was ein Skript verlangt
    fn close_hands(&mut self, rig: &Rig) {
        let fists = self.side.fists;
        for k in 0..2 {
            let (Some(e), true) = (rig.arm[k].end, fists.led[k] > 0.0) else { continue };
            let s = if k == 0 { -1.0 } else { 1.0 };
            let q = self.global[rig.arm[k].c].0 * Quat::from_axis_angle(FWD, s * (fists.now[k] - LOOSE) * 1.2);
            self.global[e].0 = self.global[e].0.slerp(q, fists.led[k]);
        }
    }
}
