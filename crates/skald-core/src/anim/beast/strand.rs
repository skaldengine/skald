//! Schwanz und Haarsträhnen als träge Ketten: Ziel ist die Ruhelage am Körper, Schwung und Luft ziehen daran.
use super::{Beast, desc::Kind, plan::Plan, pose::BeastPose};
use crate::{
    anim::{animator::Frame, cloth::SheetSim, math::mix, rig::Rig},
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

impl Beast {
    pub(super) fn strands(&mut self, f: &Frame, p: &Plan, pose: &BeastPose, global: &mut [(Quat, Vec3)]) {
        let (run, bound) = (self.beat.run, self.beat.bound);
        self.sims.resize_with(p.hair.len() + 1, SheetSim::default);
        let root = |b: usize, global: &[(Quat, Vec3)]| {
            let hold = f.rig.parent[b].max(0) as usize;
            let (q, at) = global[hold];
            (q, at + q * ((f.rig.bind[b] - f.rig.bind[hold]) * f.i.scale))
        };
        if p.tail.len() > 1 {
            let (q, at) = root(p.tail[0], global);
            let beat = (self.beat.phase * TAU).sin() * mix(6.0, 3.0, run) * self.beat.goes as u32 as f32;
            let sway = (beat - self.motion.spin * 0.10).clamp(-32.0, 32.0);
            let lift = mix(p.tail_lift, 34.0, (run * 0.8 + bound * 0.3).min(1.0)) * (1.0 - pose.loose) + pose.tail.y;
            let at = (q * quat_deg([pose.tail.x + sway, -lift, 0.0]), at);
            let stiff = if p.kind == Kind::Horse { 0.35 } else { 1.0 };
            let s = Strand { rig: f.rig, bones: &p.tail, scale: f.i.scale, at, stiff };
            s.run(&mut self.sims[0], f, self.time, self.fresh, global);
        }
        for (c, sim) in p.hair.iter().zip(&mut self.sims[1..]) {
            let s = Strand { rig: f.rig, bones: c, scale: f.i.scale, at: root(c[0], global), stiff: 0.12 };
            s.run(sim, f, self.time + c[0] as f32 * 0.7, self.fresh, global);
        }
    }
}

/// `stiff`: 1 = Schwanz mit Muskeln, 0 = loses Haar
struct Strand<'a> {
    rig: &'a Rig,
    bones: &'a [usize],
    scale: f32,
    /// Lage der Wurzel
    at: (Quat, Vec3),
    stiff: f32,
}
impl Strand<'_> {
    /// Ein Punkt mehr als Knochen
    fn rest(&self, r: usize) -> Vec3 {
        let bind = |r: usize| self.rig.bind[self.bones[r]];
        if r < self.bones.len() { bind(r) } else { bind(r - 1) * 2.0 - bind(r - 2) }
    }
    fn goal(&self, r: usize) -> Vec3 {
        self.at.1 + self.at.0 * ((self.rest(r) - self.rest(0)) * self.scale)
    }
    fn run(&self, sim: &mut SheetSim, f: &Frame, time: f32, fresh: bool, global: &mut [(Quat, Vec3)]) {
        let n = self.bones.len() + 1;
        if fresh || sim.p.len() != n {
            sim.p = (0..n).map(|r| self.goal(r)).collect();
            (sim.old, sim.at) = (sim.p.clone(), self.at);
        }
        // Der Körper nimmt die Kette mit, nur der Rest wird Schwung. Haar im Fahrtwind darf mehr nachhängen
        let turn = Quat::IDENTITY.slerp(self.at.0 * sim.at.0.inverse(), 0.6);
        let go = self.at.1 - sim.at.1;
        for q in sim.p.iter_mut().chain(&mut sim.old) {
            *q = sim.at.1 + turn * (*q - sim.at.1) + go * mix(0.80, 0.90, self.stiff);
        }
        let breeze = f.i.wind - go / f.dt.max(1e-3) * mix(0.55, 0.12, self.stiff);
        sim.at = self.at;
        let dh = f.dt / 3.0;
        for _ in 0..3 {
            (sim.p[0], sim.old[0]) = (self.at.1, self.at.1);
            for r in 1..n {
                self.push(sim, r, breeze, time, dh);
            }
            for _ in 0..4 {
                self.tie(&mut sim.p);
                self.lie_on(&mut sim.p);
            }
        }
        for p in &mut sim.p[1..] {
            p.y = p.y.max((f.ground)(p.x, p.z).0 + 0.012 * self.scale);
        }
        let mut q = self.at.0;
        for (r, b) in self.bones.iter().enumerate() {
            let (d, d0) = (sim.p[r + 1] - sim.p[r], q * (self.rest(r + 1) - self.rest(r)));
            q = (Quat::from_rotation_arc(d0.normalize_or(Vec3::Z), d.normalize_or(Vec3::Z)) * q).normalize();
            global[*b] = (q, sim.p[r]);
        }
    }
    /// Schwung, Rückstellkraft, Wind und Gewicht für einen Punkt
    fn push(&self, sim: &mut SheetSim, r: usize, breeze: Vec3, time: f32, dh: f32) {
        let x = r as f32 / (sim.p.len() - 1) as f32;
        let v = (sim.p[r] - sim.old[r]) * (1.0 - mix(2.6, 7.0, self.stiff) * dh);
        let hold = mix(3.0 + 30.0 * (1.0 - x).powi(2), 150.0 - 95.0 * x, self.stiff);
        let gust = 0.7 + 0.3 * (time * 2.7 - r as f32 * 0.6).sin() + 0.2 * (time * 7.1 - r as f32 * 1.3).sin();
        let air = breeze * gust * mix(2.4, 0.5, self.stiff) * x;
        let a = (self.goal(r) - sim.p[r]) * hold + air - Vec3::Y * mix(6.5, 2.5, self.stiff);
        let next = sim.p[r] + v + a * dh * dh;
        sim.old[r] = sim.p[r];
        sim.p[r] = next;
    }
    /// Haar, das seitlich herabhängt, bleibt außen am Hals statt hindurchzuschwingen
    fn lie_on(&self, p: &mut [Vec3]) {
        let side = |r: usize| (self.rest(r) - self.rest(0)).x;
        for (r, p) in p.iter_mut().enumerate().skip(1).filter(|(r, _)| side(*r).abs() > 0.02) {
            let least = side(r) * 0.85 * self.scale;
            let mut at = self.at.0.inverse() * (*p - self.at.1);
            if at.x * least.signum() < least.abs() {
                at.x = least;
                *p = self.at.1 + self.at.0 * at;
            }
        }
    }
    /// Abstände der Punkte halten
    fn tie(&self, p: &mut [Vec3]) {
        for r in 1..p.len() {
            let d = p[r] - p[r - 1];
            let e = d * (1.0 - self.rest(r).distance(self.rest(r - 1)) * self.scale / d.length().max(1e-5));
            if r == 1 {
                p[r] -= e;
            } else {
                p[r - 1] += e * 0.35;
                p[r] -= e * 0.65;
            }
        }
    }
}
