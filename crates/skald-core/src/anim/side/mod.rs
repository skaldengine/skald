//! Nebenknochen, die Skelette aus anderen Programmen mitbringen: Verdrehknochen in Armen und Beinen, weitere Wirbel,
//! einzelne Finger, Haare und Taschen. Aufnahmen und Posen wissen nichts von ihnen, sie folgen hier der Haltung.
//! Wer keine hat, zahlt nichts.
mod fingers;
mod springs;
#[cfg(test)]
mod tests;
mod twist;

pub(super) use springs::Springs;
pub(super) use twist::angle;

use super::{
    animator::{Animator, Frame},
    math::{FWD, damp},
    rig::Rig,
};
use glam::{Quat, Vec3};
use skald_body::spring::{Spring, SpringDesc};

/// Zuerst fingen die Finger so locker an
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
    Finger { hand: usize, axis: Vec3, joint: usize, much: f32, thumb: bool },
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
            Way::Finger { hand, axis, joint, much, thumb } => {
                own * Quat::from_axis_angle(axis, fingers::bend(fists.now[hand], joint, thumb) * much)
            }
        }
    }
}

/// Wie weit die Hände geschlossen sind: 0 = gestreckt, 0,35 = locker, 1 = Faust. Links und rechts
#[derive(Clone, Copy, Debug)]
pub struct Fists {
    /// Vom Skript verlangt, geht vor
    pub own: [Option<f32>; 2],
    /// Hält etwas so fest, und wie viele Bilder das noch gilt
    held: [(f32, u8); 2],
    /// Aus der Haltung
    pub(super) pose: [f32; 2],
    now: [f32; 2],
    /// Wie sehr das Skript gerade den einen Knochen für alle Finger führt, 0..1
    led: [f32; 2],
}
impl Default for Fists {
    fn default() -> Self {
        Self { own: [None; 2], held: [(0.0, 0); 2], pose: [LOOSE; 2], now: [LOOSE; 2], led: [0.0; 2] }
    }
}
impl Fists {
    /// Etwas liegt in der Hand. Gilt für die nächsten Haltungen, danach wieder sagen
    pub fn hold(&mut self, k: usize, much: f32) {
        self.held[k] = (much, 3);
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
    fn step(&mut self, dt: f32) {
        for k in 0..2 {
            let to = if self.own[k].is_some() { dt } else { -dt };
            self.led[k] = (self.led[k] + to / 0.15).clamp(0.0, 1.0);
            let h = &mut self.held[k];
            h.1 = h.1.saturating_sub(1);
            let goal = self.own[k].or((h.1 > 0).then_some(h.0)).unwrap_or(self.pose[k]);
            self.now[k] += (goal - self.now[k]) * damp(14.0, dt);
        }
    }
}
/// Zustand der Nebenknochen einer Figur
#[derive(Clone, Debug, Default)]
pub struct Side {
    pub fists: Fists,
    springs: Vec<(SpringDesc, Spring)>,
}

impl Animator {
    /// Alles, was Aufnahme und Schritt nicht bestimmen, an seine Eltern hängen
    pub(super) fn hang_rest(&mut self, f: &Frame) {
        let rig = f.rig;
        if !rig.helpers.is_empty() || self.side.fists.busy() {
            self.side.fists.step(f.dt);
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
