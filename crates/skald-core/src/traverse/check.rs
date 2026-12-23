//! Nachmessen, was zu sehen ist: Steckt ein Körperteil im Fels, rutscht eine Hand, reicht ein Arm nicht bis zum Griff?
//! Damit kann ein Bot prüfen, statt nur anzukommen.
use super::{Travel, ctx::Ctx, limb::FOOT};
use crate::anim::Animator;
use glam::Vec3;

/// Messung eines Bildes in Metern
#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    /// So tief steckt die schlimmste Stelle im Fels, und welcher Knochen
    pub deep: f32,
    pub part: &'static str,
    /// So weit ist eine Hand oder ein Fuß, der hält, in diesem Bild verrutscht
    pub slip: f32,
    /// So weit ist ein Glied von seinem Griff entfernt
    pub miss: f32,
}
/// Körperteile mit der Dicke von Fleisch und Stoff darum
const BODY: [(&str, f32); 9] = [
    ("head", 0.09),
    ("chest", 0.11),
    ("hips", 0.11),
    ("fore_l", 0.04),
    ("fore_r", 0.04),
    ("shin_l", 0.05),
    ("shin_r", 0.05),
    ("foot_l", 0.03),
    ("foot_r", 0.03),
];

impl Travel {
    /// `last`: Abstand jedes Glieds von seinem Griff im letzten Bild
    pub(super) fn measure(&self, a: &Animator, last: &mut [Option<Vec3>; 4], cx: &Ctx) -> Report {
        let s = cx.s;
        let mut r = Report::default();
        let Some(hips) = a.bone_pos("hips") else { return r };
        // Von einer dieser freien Stellen aus muss jedes Körperteil zu sehen sein, sonst liegt eine Wand davor
        let eyes = [(0.45, 0.15), (0.40, 1.10), (0.55, -0.55)].map(|(o, y)| hips + (self.out * o + Vec3::Y * y) * s);
        let eyes: Vec<Vec3> = eyes.into_iter().filter(|e| cx.feel.free(*e, 0.02)).collect();
        if !eyes.is_empty() {
            for (n, thick) in BODY {
                let Some(p) = a.bone_pos(n) else { continue };
                let mut deep = cx.feel.nearest(p, thick * s).map_or(0.0, |(d, _, _)| thick * s - d);
                let hidden = |eye: &Vec3| {
                    let d = p - *eye;
                    cx.feel.ray(*eye, d, d.length()).map_or(0.0, |h| (h.pos - p).dot(h.normal).max(0.0))
                };
                let behind = eyes.iter().map(hidden).fold(f32::MAX, f32::min);
                if behind > 0.0 {
                    deep = deep.max(behind + thick * s);
                }
                if deep > r.deep {
                    (r.deep, r.part) = (deep, n);
                }
            }
        }
        for (k, l) in self.limbs.0.iter().enumerate() {
            let name = ["hand_l", "hand_r", "foot_l", "foot_r"][k];
            let Some(p) = a.bone_pos(name).filter(|_| l.holds()) else {
                last[k] = None;
                continue;
            };
            let off = p - l.grip.at;
            if let Some(old) = last[k].replace(off) {
                r.slip = r.slip.max(off.distance(old));
            }
            // Von der Handwurzel zum Griff sind es neun Zentimeter, vom Knöchel zum Ballen achtzehn
            let long = if k < FOOT { 0.092 } else { 0.17 } * s;
            r.miss = r.miss.max(off.length() - long);
        }
        r
    }
}
