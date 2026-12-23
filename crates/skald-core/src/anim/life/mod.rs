//! Leben, das in keiner Aufnahme steckt: Gewicht beim Anlaufen, Bremsen und Wenden, der Blick voraus, die Haltung eines
//! Müden, Verletzten oder Beladenen, Vorsicht auf unebenem Boden und das Zucken unter einem Treffer. Alles liegt auf der
//! fertigen Haltung, gerechnet wie aufgenommen, und kostet nichts, solange es nichts zu tun gibt.
mod area;
mod bearing;
mod jolt;
mod leap;
mod strain;

pub use area::Area;
pub use strain::Strain;

use super::{
    animator::{Animator, Frame},
    legs::Foot,
    math::damp,
    motion::{RigMap, swing},
    pose::Pose,
};
use bearing::Bearing;
use glam::{Quat, Vec3};
use jolt::Jolt;
use leap::Leap;
use serde::Deserialize;
use skald_asset::motion::{BonePose, Human as H};
use std::sync::{Arc, OnceLock};
use strain::Walk;

/// `[life]` in einer Figurendatei. 1 = wie ein Mensch, 0 = aus
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LifeDesc {
    /// Der Körper sinkt und federt beim Anlaufen, Bremsen und Wenden, ohne Aufnahmen auch bei Sprung und Landung
    pub weight: f32,
    /// Kopf und Brust drehen sich vor den Beinen dorthin, wohin es geht
    pub lead: f32,
    /// Wie sehr man Müdigkeit, Verletzung und Last sieht
    pub worn: f32,
    /// Vorsichtig auf unebenem Boden
    pub uneven: f32,
}
impl Default for LifeDesc {
    fn default() -> Self {
        Self { weight: 1.0, lead: 1.0, worn: 1.0, uneven: 1.0 }
    }
}
/// Plätze in [`Posture::turn`]
const SPINE: usize = 0;
const CHEST: usize = 1;
const NECK: usize = 2;
const HEAD: usize = 3;
const CLAV: [usize; 2] = [4, 5];
const ARM: [usize; 2] = [6, 7];

/// Was zu einer Haltung dazukommt
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Posture {
    /// Drehungen gegen den Elternknochen um Achsen der Figur, Bogenmaß
    turn: [Vec3; 8],
    /// Verschiebung der Hüfte, Meter bei 1,80 m
    pub root: Vec3,
    /// So weit hält sie jeden Arm vor dem Bauch, 0..1
    fold: [f32; 2],
}
impl Posture {
    /// Auf die Knochen legen, alles außer `root` und `fold`
    pub fn lay(&self, p: &mut BonePose) {
        let put = |rot: &mut Quat, up: Quat, v: Vec3| {
            if v != Vec3::ZERO {
                *rot = (up.inverse() * Quat::from_scaled_axis(v) * up * *rot).normalize();
            }
            up * *rot
        };
        let hips = p.rot[H::HIPS];
        let spine = put(&mut p.rot[H::SPINE], hips, self.turn[SPINE]);
        let chest = put(&mut p.rot[H::CHEST], spine, self.turn[CHEST]);
        let neck = put(&mut p.rot[H::NECK], chest, self.turn[NECK]);
        put(&mut p.rot[H::HEAD], neck, self.turn[HEAD]);
        for k in 0..2 {
            let clav = put(&mut p.rot[H::CLAV[k]], chest, self.turn[CLAV[k]]);
            put(&mut p.rot[H::ARM[k]], clav, self.turn[ARM[k]]);
        }
    }
    /// Dasselbe für eine Haltung aus Text, deren Arme und Beine erst danach gerechnet werden
    fn lay_keys(&self, p: &mut Pose) {
        let q = Quat::from_scaled_axis;
        p.hips += self.root;
        p.spine = q(self.turn[SPINE]) * p.spine;
        p.chest = q(self.turn[CHEST]) * p.chest;
        p.head = q(self.turn[NECK] + self.turn[HEAD]) * p.head;
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            // Die Hand zählt ab der Mitte zwischen den Schultern
            let on = Vec3::new(s * 0.19, 0.0, 0.0);
            p.hand[k] = on + q(self.turn[ARM[k]]) * (p.hand[k] - on);
            p.hand[k] = p.hand[k].lerp(Vec3::new(s * 0.03, -0.40, -0.27), self.fold[k]);
        }
    }
}
/// Was `live` über die Haltung dieses Bildes wissen muss
pub(super) struct Beat {
    /// Welche Füße stehen
    pub stands: [bool; 2],
    /// So weit schaut der Kopf in der Haltung schon zur Seite, Bogenmaß, links positiv
    pub own: f32,
    /// Etwas anderes führt den Blick
    pub looks: bool,
}
#[derive(Clone, Default)]
pub struct Life {
    pub desc: LifeDesc,
    pub strain: Strain,
    bearing: Bearing,
    jolt: Jolt,
    leap: Leap,
    /// So viel Raum lässt eine Handlung der eigenen Haltung
    room: f32,
    /// Was in diesem Bild dazukam
    pub(super) now: Posture,
}
impl Life {
    /// Sieht man ihr gerade etwas Eigenes an?
    pub(super) fn calm(&self) -> bool {
        self.strain.well() && self.jolt.rests() && self.bearing.rough < 0.15
    }
    /// So viel schneller folgen die Schritte aufeinander, 0.3 = um drei Zehntel
    pub(super) fn brisk(&self) -> f32 {
        self.strain.brisk * self.desc.worn.clamp(0.0, 1.5) + 0.1 * self.careful()
    }
    /// Dasselbe ohne das Hinken: für den Gang, dessen Schrittlänge sich mitten im Schritt nicht ändern darf
    pub(super) fn even(&self) -> f32 {
        self.strain.hurry * self.desc.worn.clamp(0.0, 1.5) + 0.1 * self.careful()
    }
    /// Um so viel höher oder niedriger geht ein Fuß durch die Luft
    pub(super) fn lift(&self) -> f32 {
        let tired = self.strain.tired * self.desc.worn.clamp(0.0, 1.0);
        (1.0 + 0.6 * self.careful()) * (1.0 - 0.45 * tired)
    }
    fn careful(&self) -> f32 {
        self.bearing.rough * self.desc.uneven.clamp(0.0, 2.0)
    }
    /// Was man ihr ansieht, für `skald anim explain`
    pub(super) fn explain(&self) -> Option<serde_json::Value> {
        let two = |x: f32| (f64::from(x) * 100.0).round() / 100.0;
        let s = &self.strain;
        (!self.calm()).then(|| {
            serde_json::json!({
                "tired": two(s.tired), "load": two(s.load), "sore": s.list(), "uneven": two(self.bearing.rough),
                "sinks_cm": two(-100.0 * self.now.root.y),
            })
        })
    }
}
/// Eingebaut: auf das linke oder rechte Knie gehen und wieder aufstehen
pub fn kneel(k: usize) -> Arc<super::Clip> {
    const FILE: &str = include_str!("kneel.toml");
    static SET: OnceLock<super::ClipSet> = OnceLock::new();
    let parse = || super::ClipSet::parse(FILE, "kneel.toml", &super::motion::Libs::default());
    SET.get_or_init(|| parse().expect("kneel.toml")).0[Area::Leg(k).knee()].clone()
}

impl Animator {
    /// Ein Bild weiter. Was herauskommt, gehört auf die Haltung und steht danach auch in `life.now`
    pub(super) fn live(&mut self, f: &Frame, b: &Beat) -> Posture {
        let free = f.i.hold.is_none() && self.saddle.is_none();
        let busy = !free || !self.layers.is_empty() || self.aim.is_some();
        let effort = self.breath.effort * self.breath.deep.clamp(0.0, 1.0);
        let (fresh, l) = (self.fresh, &mut self.life);
        let room = if busy { 0.0 } else { 1.0 };
        l.room = if fresh { room } else { l.room + (room - l.room) * damp(6.0, f.dt) };
        let mut out = Posture::default();
        l.bearing.step(&l.desc, f, b, (fresh, free, l.room), &mut out);
        let w = l.desc.worn * l.room;
        l.strain.step(&Walk { pace: f.i.vel.length() / f.u, stands: b.stands, effort, fresh }, w, f.dt, &mut out);
        l.jolt.step(f, &mut out);
        l.now = out;
        out
    }
    /// Für Figuren, deren Haltung allein aus Text kommt
    pub(super) fn live_keys(&mut self, f: &Frame, pose: &mut Pose, stands: [bool; 2]) {
        self.live(f, &Beat { stands, own: 0.0, looks: f.i.look.is_some() }).lay_keys(pose);
        // Eine Animation, die auch die Beine führt, landet auf ihre Art. Wer liegt, geht nicht in die Knie
        let led = self.playing().any(|(c, _, w)| !c.upper && w > 0.1);
        let free = f.i.hold.is_none() && self.saddle.is_none() && !led;
        self.life.bearing.land(self.life.desc.weight, free, f);
    }
    /// Worauf die Füße in diesem Bild stehen: Daran merkt sie, wie uneben es ist
    pub(super) fn feel_ground(&mut self, f: &Frame, feet: &[Foot; 2], stands: [bool; 2]) {
        if self.life.desc.uneven > 0.0 {
            self.life.bearing.feel(f, feet, stands);
        }
    }
    /// Verletzte Arme und einen verletzten Bauch hält sie. An den fertigen Knochen
    pub(super) fn fold_arms(&mut self, f: &Frame, map: &RigMap) {
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            let w = self.life.now.fold[k];
            let get = |i: usize| map.bone[i];
            let (Some(chest), Some(a), Some(b), Some(c)) =
                (get(H::CHEST), get(H::ARM[k]), get(H::FORE[k]), get(H::HAND[k]))
            else {
                continue;
            };
            if w < 0.01 {
                continue;
            }
            let body = self.global[chest].0;
            // Oberarm am Körper, Unterarm quer davor
            for (from, to, dir) in
                [(a, b, Vec3::new(s * 0.20, -0.95, -0.20)), (b, c, Vec3::new(-s * 0.65, 0.12, -0.75))]
            {
                let now = (self.global[to].1 - self.global[from].1).normalize_or(body * Vec3::NEG_Y);
                let q = Quat::from_rotation_arc(now, body * dir.normalize());
                swing(&mut self.global, &f.rig.parent, from, Quat::IDENTITY.slerp(q, w.min(1.0)));
            }
        }
    }
    /// Treffer an einer Stelle der Welt: Kopf, Rumpf, Arm und Bein geben jeder auf seine Art nach. `dir` wie bei
    /// `flinch`: wohin und wie stark, 2 = ein Schubs, 8 = ein schwerer Schlag
    pub fn flinch_at(&mut self, dir: Vec3, at: Vec3) {
        if !self.rig.human() {
            return self.flinch(dir);
        }
        let area = self.struck(at);
        self.life.jolt.hit(area, dir, at - self.global[self.rig.spine[2]].1);
    }
    /// Kniet sie gerade nach einem Treffer?
    pub fn kneels(&self) -> bool {
        self.current().is_some_and(|c| [0, 1].iter().any(|k| c.0 == Area::Leg(*k).knee()))
    }
}

#[cfg(test)]
mod tests;
