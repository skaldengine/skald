//! Haltungen eines Skeletts auf die Knochen einer Figur legen, auch wenn deren Arme und Beine anders stehen oder
//! andere Längen haben. Das Umrechnen ist je Knochen eine feste Drehung.
use super::super::{animator::Frame, rig::Rig};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Skeleton};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct RigMap {
    pub skel: Arc<Skeleton>,
    /// Knochen der Figur, `None`: hat sie nicht
    pub bone: Vec<Option<usize>>,
    /// Dreht die Ruhelage der Figur in die des Skeletts
    turn: Option<Vec<Quat>>,
}
impl RigMap {
    pub fn human(rig: &Rig) -> Self {
        let skel = Skeleton::human();
        let mut bone = vec![None; H::COUNT];
        rig.spine.iter().enumerate().for_each(|(i, b)| bone[i] = Some(*b));
        for k in 0..2 {
            let (a, l) = (&rig.arm[k], &rig.leg[k]);
            bone[H::CLAV[k]] = Some(rig.clav[k]);
            (bone[H::ARM[k]], bone[H::FORE[k]], bone[H::HAND[k]]) = (Some(a.a), Some(a.b), Some(a.c));
            bone[H::FINGERS[k]] = a.end;
            (bone[H::LEG[k]], bone[H::SHIN[k]], bone[H::FOOT[k]]) = (Some(l.a), Some(l.b), Some(l.c));
            bone[H::TOE[k]] = rig.toe[k];
        }
        let rest = skel.rest();
        let mut turn = vec![Quat::IDENTITY; H::COUNT];
        for k in 0..2 {
            // Richtung jedes Glieds in Ruhe: die der Figur auf die des Skeletts drehen
            for (i, j) in [
                (H::CLAV[k], H::ARM[k]),
                (H::ARM[k], H::FORE[k]),
                (H::FORE[k], H::HAND[k]),
                (H::LEG[k], H::SHIN[k]),
                (H::SHIN[k], H::FOOT[k]),
            ] {
                if let (Some(a), Some(b)) = (bone[i], bone[j]) {
                    let own = (rig.bind[b] - rig.bind[a]).normalize_or(Vec3::NEG_Y);
                    turn[i] = Quat::from_rotation_arc(own, (rest[j] - rest[i]).normalize());
                }
            }
            (turn[H::HAND[k]], turn[H::FINGERS[k]]) = (turn[H::FORE[k]], turn[H::FORE[k]]);
        }
        let plain = turn.iter().all(|q| q.angle_between(Quat::IDENTITY) < 2e-3);
        Self { skel: Arc::new(skel), bone, turn: (!plain).then_some(turn) }
    }
    /// Kein Mensch: Knochen gleichen Namens, ohne Umrechnen
    pub fn by_name(rig: &Rig, skel: Arc<Skeleton>) -> Self {
        let bone = skel.names.iter().map(|n| rig.bone(n)).collect();
        Self { skel, bone, turn: None }
    }
    /// Eine Haltung des Skeletts für diese Figur umrechnen
    pub fn fit(&self, p: &mut BonePose) {
        let Some(t) = &self.turn else { return };
        for (i, q) in p.rot.iter_mut().enumerate() {
            let up = if self.skel.parent[i] < 0 { Quat::IDENTITY } else { t[self.skel.parent[i] as usize] };
            *q = up.inverse() * *q * t[i];
        }
    }
    /// Dasselbe für die Finger der Hand `k`
    pub(super) fn fit_hand(&self, k: usize, fingers: &mut [Quat]) {
        let Some(t) = self.turn.as_ref().map(|t| t[H::HAND[k]]) else { return };
        fingers.iter_mut().for_each(|q| *q = t.inverse() * *q * t);
    }
    /// Dasselbe für ein Ding in der rechten Hand
    pub(super) fn fit_thing(&self, (p, q): (Vec3, Quat)) -> (Vec3, Quat) {
        let t = self.turn.as_ref().map_or(Quat::IDENTITY, |t| t[H::HAND[1]].inverse());
        (t * p, t * q)
    }
    /// Haltung aus den Knochen in der Welt ablesen
    pub(in super::super) fn read(&self, f: &Frame, global: &[(Quat, Vec3)], out: &mut BonePose) {
        out.rot.resize(self.skel.len(), Quat::IDENTITY);
        let back = f.ry.inverse();
        for i in 0..self.skel.len() {
            let Some(b) = self.bone[i] else {
                out.rot[i] = Quat::IDENTITY;
                continue;
            };
            let up = match self.skel.parent[i] {
                p if p < 0 => f.ry,
                p => self.bone[p as usize].map_or(f.ry, |b| global[b].0),
            };
            out.rot[i] = (up.inverse() * global[b].0).normalize();
        }
        if let Some(b) = self.bone[0] {
            out.root = back * (global[b].1 - f.i.pos) / f.u;
        }
    }
    /// Was `write` geschrieben hat, um `by` verschieben: dasselbe, wie es mit einer anderen Hüfte neu zu schreiben,
    /// solange sich keine Drehung geändert hat
    pub(in super::super) fn shift(&self, by: Vec3, global: &mut [(Quat, Vec3)]) {
        for (b, up) in self.bone.iter().zip(&self.skel.parent) {
            if let Some(b) = b.filter(|_| *up < 0 || self.bone[*up as usize].is_some()) {
                global[b].1 += by;
            }
        }
    }
    /// Haltung in die Knochen der Figur schreiben
    pub(in super::super) fn write(&self, f: &Frame, p: &BonePose, global: &mut [(Quat, Vec3)]) {
        for i in 0..self.skel.len() {
            let Some(b) = self.bone[i] else { continue };
            global[b] = match self.skel.parent[i] {
                q if q < 0 => (f.ry * p.rot[i], f.i.pos + f.ry * (p.root * f.u)),
                q => {
                    let Some(a) = self.bone[q as usize] else { continue };
                    let (r, t) = global[a];
                    ((r * p.rot[i]).normalize(), t + r * f.off(b, a))
                }
            };
        }
    }
}
