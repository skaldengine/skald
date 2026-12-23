//! Müde, verletzt, beladen: Was ein Skript über den Zustand der Figur sagt, sieht man an ihrer Haltung und ihrem Schritt.
use super::{ARM, Area, CHEST, CLAV, HEAD, NECK, Posture, SPINE};
use crate::anim::math::{damp, smooth};
use glam::Vec3;

/// Plätze in `now`. Grad: vorgebeugt, nach rechts geneigt, Kopf gesenkt, Schultern nach vorn. Meter bei 1,80 m: Hüfte
/// tiefer, Hüfte nach rechts. Grad: Arme abgespreizt. 0..1: Arme vor dem Bauch
const BOW: usize = 0;
const ROLL: usize = 1;
const NOD: usize = 2;
const HUNCH: usize = 3;
const SINK: usize = 4;
const SHIFT: usize = 5;
const WIDE: [usize; 2] = [6, 7];
const FOLD: [usize; 2] = [8, 9];

#[derive(Clone, Debug, Default)]
pub struct Strain {
    /// Müde, 0..1
    pub tired: f32,
    /// Last als Anteil des eigenen Gewichts, und wo: −1 = linke Hand, 0 = Rücken, 1 = rechte Hand
    pub load: f32,
    pub side: f32,
    /// Wie weh jeder Teil tut, 0..1, siehe `Area::index`
    sore: [f32; 7],
    now: [f32; 10],
    /// So viel schneller geht sie: in diesem Augenblick, und im Schnitt durch die Last
    pub(super) brisk: f32,
    pub(super) hurry: f32,
}
/// Wie sie gerade geht
pub(super) struct Walk {
    /// m/s bei 1,80 m
    pub pace: f32,
    pub stands: [bool; 2],
    /// Außer Atem, 0..1
    pub effort: f32,
    pub fresh: bool,
}
impl Strain {
    pub fn sore(&self, a: Area) -> f32 {
        self.sore[a.index()]
    }
    pub fn set_sore(&mut self, a: Area, v: f32) {
        self.sore[a.index()] = v.clamp(0.0, 1.0);
    }
    /// Wieder kerngesund. Was man ihr noch ansieht, klingt aus
    pub fn clear(&mut self) {
        (self.tired, self.load, self.side, self.sore) = Default::default();
    }
    /// Was weh tut
    pub(super) fn list(&self) -> Vec<&'static str> {
        Area::ALL.into_iter().filter(|a| self.sore(*a) > 0.0).map(Area::name).collect()
    }
    /// Kerngesund und nichts zu tragen
    pub(super) fn well(&self) -> bool {
        self.tired <= 0.0 && self.load <= 0.0 && self.sore.iter().all(|v| *v <= 0.0)
    }
    fn goal(&self, s: &Walk) -> [f32; 10] {
        let mut g = [0.0; 10];
        let goes = smooth(((s.pace - 0.3) / 1.0).clamp(0.0, 1.0));
        // Steht sie nur auf einem Bein, dann auf welchem: −1 links, 1 rechts
        let one = match s.stands {
            [true, false] => -1.0,
            [false, true] => 1.0,
            _ => 0.0,
        };
        // Außer Atem im Stehen: das übernimmt der Atem selbst
        let t = self.tired.max(0.4 * s.effort * goes);
        g[BOW] += 11.0 * t;
        g[NOD] += 9.0 * t;
        g[HUNCH] += 6.0 * t;
        g[SINK] += 0.02 * t;
        g[ROLL] += 3.5 * self.tired * one * goes;
        let l = 1.0 - (-2.2 * self.load.max(0.0)).exp();
        let back = 1.0 - self.side.abs().min(1.0);
        g[BOW] += 17.0 * l * back;
        g[HUNCH] += 4.0 * l * back;
        g[SINK] += 0.035 * l;
        // Weg von der Seite, an der es zieht, der freie Arm hält dagegen
        g[ROLL] -= 8.0 * l * self.side;
        g[WIDE[if self.side > 0.0 { 0 } else { 1 }]] += 14.0 * l * self.side.abs();
        g[NOD] += 14.0 * self.sore(Area::Head);
        let trunk = self.sore(Area::Chest).max(self.sore(Area::Belly));
        g[BOW] += 15.0 * trunk;
        g[SINK] += 0.03 * trunk;
        g[FOLD[0]] = 0.9 * trunk;
        for (k, side) in [(0, -1.0), (1, 1.0)] {
            let arm = self.sore(Area::Arm(k));
            g[FOLD[k]] = g[FOLD[k]].max(arm);
            g[ROLL] += 3.0 * arm * side;
            g[HUNCH] += 3.0 * arm;
            let leg = self.sore(Area::Leg(k));
            // Im Gehen wirft sie sich kurz über das wunde Bein und fällt auf das gesunde, im Stehen ruht sie auf diesem
            let (on, off) = ((one == side) as u32 as f32 * goes, (one == -side) as u32 as f32 * goes);
            g[ROLL] += 7.0 * leg * side * on - 3.0 * leg * side * (1.0 - goes);
            g[BOW] += 4.0 * leg * on;
            g[SINK] += 0.03 * leg * off;
            g[SHIFT] -= 0.035 * leg * side * (1.0 - goes);
            g[WIDE[0]] += 7.0 * leg * goes;
            g[WIDE[1]] += 7.0 * leg * goes;
        }
        g
    }
    /// `w`: wie viel davon man sieht
    pub(super) fn step(&mut self, s: &Walk, w: f32, dt: f32, out: &mut Posture) {
        if self.well() && s.effort < 0.05 && self.now.iter().all(|v| v.abs() < 1e-3) {
            (self.brisk, self.hurry) = (0.0, 0.0);
            return;
        }
        let goal = self.goal(s);
        let k = if s.fresh { 1.0 } else { damp(8.0, dt) };
        self.now.iter_mut().zip(goal).for_each(|(n, g)| *n += (g * w - *n) * k);
        // Auf dem wunden Bein bleibt sie nur kurz
        let only = |k: usize| s.stands[k] && !s.stands[1 - k];
        let limp: f32 = (0..2).filter(|k| only(*k)).map(|k| self.sore(Area::Leg(k))).sum();
        self.hurry = 0.15 * (1.0 - (-2.2 * self.load.max(0.0)).exp());
        self.brisk = self.hurry + 0.5 * limp;
        self.show(out);
    }
    fn show(&self, out: &mut Posture) {
        let (n, r) = (&self.now, |v: f32| v.to_radians());
        // Vorn ist −z: Nach vorn beugt eine Drehung um −x, nach rechts neigt eine um −z
        let trunk = Vec3::new(-r(n[BOW]), 0.0, -r(n[ROLL])) * 0.5;
        out.turn[SPINE] += trunk;
        out.turn[CHEST] += trunk;
        // Der Blick bleibt fast waagrecht, außer sie lässt den Kopf hängen
        let head = Vec3::new(r(0.6 * n[BOW] - n[NOD]), 0.0, r(0.6 * n[ROLL])) * 0.5;
        out.turn[NECK] += head;
        out.turn[HEAD] += head;
        for (k, side) in [(0, -1.0), (1, 1.0)] {
            out.turn[CLAV[k]] += Vec3::new(0.0, r(n[HUNCH]) * side, r(-0.5 * n[HUNCH]) * side);
            out.turn[ARM[k]].z += r(n[WIDE[k]]) * side;
            out.fold[k] = out.fold[k].max(n[FOLD[k]].clamp(0.0, 1.0));
        }
        out.root += Vec3::new(n[SHIFT], -n[SINK], 0.0);
    }
}
