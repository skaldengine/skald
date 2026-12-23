//! Zucken unter einem Treffer: Jeder Teil des Körpers hängt an einer Feder. Wo es trifft und woher, entscheidet, welche
//! ausschlagen: Am Kopf reißt es den Kopf herum, im Bauch klappt sie zusammen, am Bein sackt sie ein.
use super::{ARM, Area, CHEST, HEAD, NECK, Posture, SPINE};
use crate::anim::{animator::Frame, math::swing_out};
use glam::Vec3;

/// Steife und Dämpfung der Federn, Rumpf wie bei `flinch`
const BODY: (f32, f32) = (13.8, 0.62);
const LIMB: (f32, f32) = (10.0, 0.5);
/// Schneller schlägt nichts aus, rad/s, und weiter auch nicht
const FAST: f32 = 24.0;
const WIDE: f32 = 0.9;

#[derive(Clone, Copy, Debug, Default)]
struct Joint {
    x: Vec3,
    v: Vec3,
}
#[derive(Clone, Debug, Default)]
pub(super) struct Jolt {
    /// Noch nicht verteilt: Stelle, Richtung und Abstand von der Brust, in der Welt
    new: Vec<(Area, Vec3, Vec3)>,
    joint: [Joint; 8],
    hips: Joint,
    on: bool,
}
impl Jolt {
    pub fn hit(&mut self, area: Area, dir: Vec3, off: Vec3) {
        // Mehr als das trifft niemanden in einem Bild einzeln
        if self.new.len() < 16 {
            self.new.push((area, dir, off));
        }
    }
    pub fn rests(&self) -> bool {
        !self.on && self.new.is_empty()
    }
    /// `v` und `off` in Figurachsen, `off` in Metern bei 1,80 m
    fn spread(&mut self, area: Area, v: Vec3, off: Vec3) {
        // Kippt, was darüber liegt, in die Richtung des Schlags, und dreht ihn um die eigene Achse
        let over = Vec3::Y.cross(v);
        let twist = Vec3::Y * ((off.z * v.x - off.x * v.z) / 0.2).clamp(-12.0, 12.0);
        let mut add = |b: usize, w: Vec3| self.joint[b].v += w;
        match area {
            Area::Head => {
                add(NECK, over * 0.60 + twist * 0.45);
                add(HEAD, over * 0.70 + twist * 0.30);
                add(CHEST, over * 0.15);
                add(SPINE, over * 0.10);
            }
            Area::Chest => {
                add(SPINE, over * 0.50 + twist * 0.35);
                add(CHEST, over * 0.45 + twist * 0.55);
                // Der Kopf bleibt zurück
                add(NECK, over * -0.30 - twist * 0.35);
                add(HEAD, over * -0.30 - twist * 0.25);
            }
            Area::Belly => {
                self.hips.v += v * 0.25;
                add(SPINE, over * -0.55 + twist * 0.25);
                add(CHEST, over * -0.45);
                add(NECK, over * 0.20);
            }
            Area::Arm(k) => {
                // Der Arm hängt: Seine Hand soll in Richtung des Schlags
                add(ARM[k], over * -1.3);
                add(SPINE, over * 0.15 + twist * 0.25);
                add(CHEST, over * 0.15 + twist * 0.45);
                add(HEAD, twist * -0.30);
            }
            Area::Leg(k) => {
                let (side, hard) = (if k == 0 { -1.0 } else { 1.0 }, v.length());
                self.hips.v += v * 0.15 - Vec3::Y * (0.40 * hard);
                // Zur getroffenen Seite einknicken, nach vorn gebeugt
                add(SPINE, Vec3::new(-0.35, 0.0, -0.35 * side) * hard);
                add(CHEST, over * -0.20);
                add(NECK, Vec3::new(0.15, 0.0, 0.20 * side) * hard);
            }
        }
        self.on = true;
        self.joint.iter_mut().for_each(|j| j.v = j.v.clamp_length_max(FAST));
        self.hips.v = self.hips.v.clamp_length_max(5.0);
    }
    pub fn step(&mut self, f: &Frame, out: &mut Posture) {
        if self.rests() {
            return;
        }
        let back = f.ry.inverse();
        for (area, v, off) in std::mem::take(&mut self.new) {
            self.spread(area, back * v, back * off / f.u.max(1e-3));
        }
        let mut left = 0.0f32;
        for (b, j) in self.joint.iter_mut().enumerate() {
            let (rate, soft) = if ARM.contains(&b) { LIMB } else { BODY };
            swing_out(&mut j.x, &mut j.v, rate, soft, f.dt);
            j.x = j.x.clamp_length_max(WIDE);
            out.turn[b] += j.x;
            left = left.max(j.x.length() + 0.05 * j.v.length());
        }
        let h = &mut self.hips;
        swing_out(&mut h.x, &mut h.v, BODY.0, BODY.1, f.dt);
        h.x = h.x.clamp_length_max(0.20);
        out.root += h.x;
        if left.max(h.x.length() + 0.05 * h.v.length()) < 2e-3 {
            *self = Self::default();
        }
    }
}
