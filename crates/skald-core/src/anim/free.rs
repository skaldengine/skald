//! Freie Körper ohne Menschenform: Die Wirbelsäule liegt auf einer Linie, der Rest hängt daran, Haare wehen nach.
use super::{
    animator::{Animator, Input, Line},
    cloth::SheetSim,
    math::turn_to,
    own::Stage,
    rig::Rig,
};
use glam::{Quat, Vec3};
use std::cell::Cell;

/// Punkt, Richtung und Oben an der Stelle `s` (Meter) eines Linienzugs, vorne und hinten gerade verlängert
fn along(line: &Line, len: &[f32], s: f32) -> (Vec3, Vec3) {
    let n = line.at.len();
    let k = len.partition_point(|l| *l <= s).clamp(1, n - 1);
    let t = (s - len[k - 1]) / (len[k] - len[k - 1]).max(1e-5);
    let up = if line.up.len() == n { line.up[k - 1].lerp(line.up[k], t.clamp(0.0, 1.0)) } else { Vec3::Y };
    (line.at[k - 1] + (line.at[k] - line.at[k - 1]) * t, up)
}
/// Aufsummierte Länge eines Linienzugs aus diesen Teilstücken
fn lengths(sum: &mut Vec<f32>, parts: impl Iterator<Item = f32>) {
    let mut far = 0.0;
    sum.clear();
    sum.push(far);
    sum.extend(parts.map(|l| {
        far += l;
        far
    }));
}
/// Platz zum Rechnen, von einem Körper zum nächsten derselbe
#[derive(Default)]
struct Room {
    /// Welche Knochen schon liegen
    set: Vec<bool>,
    /// Weg bis zu jedem Punkt der Linie und bis zu jedem Wirbel
    len: Vec<f32>,
    rest: Vec<f32>,
}
thread_local! {
    static ROOM: Cell<Room> = Cell::default();
}

impl Rig {
    /// Länge der Kette eines freien Körpers in Metern bei Größe 1
    pub fn long(&self) -> Option<f32> {
        let f = self.free.as_ref()?;
        Some(f.body.windows(2).map(|w| self.bind[w[0]].distance(self.bind[w[1]])).sum())
    }
}
impl Animator {
    /// Freier Körper: Wirbelsäule auf die Linie legen, Rest hängt daran, Haare wehen nach.
    pub fn solve_free(&mut self, i: &Input, dt: f32) {
        let rig = self.rig.clone();
        let Some(f) = &rig.free else { return };
        self.age_base(dt);
        let mut room = ROOM.take();
        room.set.clear();
        room.set.resize(rig.bind.len(), false);
        if self.line.at.len() > 1 {
            self.lay_spine(&rig, &f.body, i.scale, &mut room);
            f.body.iter().for_each(|b| room.set[*b] = true);
        }
        let set = &mut room.set;
        self.hang_free(&rig, f.body[0], set, i);
        // Was auf der Linie liegt, bleibt dort, und was darüber hängt, mit ihm
        for b in (0..set.len()).rev().filter(|b| rig.parent[*b] >= 0) {
            set[rig.parent[b] as usize] |= set[b];
        }
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        self.play_own(&Stage { rig: &rig, i, dt, ry, fixed: set });
        ROOM.set(room);
        self.sheets.resize_with(f.hair.len(), Default::default);
        for (h, (c, sim)) in f.hair.iter().zip(&mut self.sheets).enumerate() {
            let hair = Hair { rig: &rig, bones: c, scale: i.scale, at: self.global[c[0]] };
            hair.blow(sim, self.fresh, Air { wind: i.wind, time: self.time, nr: h as f32 }, dt);
            hair.write(&sim.p, &mut self.global);
        }
        self.fresh = false;
        self.write_skin(i.scale);
    }
    /// Drehung, die ein Skript diesem Knochen gibt
    fn turned(&self, b: usize) -> Quat {
        self.line.turn.get(&b).copied().unwrap_or(Quat::IDENTITY)
    }
    fn lay_spine(&mut self, rig: &Rig, body: &[usize], scale: f32, room: &mut Room) {
        let (len, rest) = (&mut room.len, &mut room.rest);
        lengths(len, self.line.at.windows(2).map(|w| w[0].distance(w[1])));
        lengths(rest, body.windows(2).map(|w| rig.bind[w[0]].distance(rig.bind[w[1]]) * scale));
        let step = rest.last().unwrap() / (body.len() - 1) as f32;
        for (k, &b) in body.iter().enumerate() {
            let (p, up) = along(&self.line, len, rest[k]);
            let d = along(&self.line, len, rest[k] + step * 0.6).0 - along(&self.line, len, rest[k] - step * 0.6).0;
            let d0 = rig.bind[body[(k + 1).min(body.len() - 1)]] - rig.bind[body[k.max(1) - 1]];
            let q = turn_to((d, d.cross(up).normalize_or(Vec3::X)), (d0, d0.cross(Vec3::Y).normalize_or(Vec3::X)));
            self.global[b] = (q * self.turned(b), p);
        }
    }
    /// Alles, was nicht auf der Linie liegt (`set`), hängt an Eltern oder am ersten Knochen der Wirbelsäule.
    fn hang_free(&mut self, rig: &Rig, first: usize, set: &[bool], i: &Input) {
        let anchor = set[first].then(|| self.global[first]);
        for b in (0..rig.bind.len()).filter(|b| !set[*b]) {
            let (q, t, from) = match (rig.parent[b], anchor) {
                (p, _) if p >= 0 => (self.global[p as usize].0, self.global[p as usize].1, rig.bind[p as usize]),
                (_, Some(a)) => (a.0, a.1, rig.bind[first]),
                _ => (Quat::from_rotation_y(i.yaw.to_radians()), i.pos, Vec3::ZERO),
            };
            self.global[b] = (q * self.turned(b), t + q * ((rig.bind[b] - from) * i.scale));
        }
    }
}

/// Haare, Barteln, Schwanzfedern: eine Kette, die der Luft nachgibt
struct Hair<'a> {
    rig: &'a Rig,
    bones: &'a [usize],
    scale: f32,
    /// Lage des ersten Knochens
    at: (Quat, Vec3),
}
struct Air {
    wind: Vec3,
    time: f32,
    /// Nummer der Kette, damit nicht alle im Takt wehen
    nr: f32,
}
impl Hair<'_> {
    /// Punkte der Kette: ein Ende mehr als Knochen
    fn len(&self) -> usize {
        self.bones.len() + 1
    }
    fn rest(&self, r: usize) -> Vec3 {
        let bind = |r: usize| self.rig.bind[self.bones[r]];
        if r < self.bones.len() { bind(r) } else { bind(r - 1) * 2.0 - bind(r - 2) }
    }
    fn goal(&self, r: usize) -> Vec3 {
        self.at.1 + self.at.0 * ((self.rest(r) - self.rest(0)) * self.scale)
    }
    fn blow(&self, sim: &mut SheetSim, fresh: bool, air: Air, dt: f32) {
        if sim.p.len() != self.len() || fresh {
            sim.p = (0..self.len()).map(|r| self.goal(r)).collect();
            sim.old = sim.p.clone();
        }
        let sub = 3;
        let dh = dt / sub as f32;
        for k in 0..sub {
            sim.p[0] = sim.p[0].lerp(self.at.1, 1.0 / (sub - k) as f32);
            sim.old[0] = sim.p[0];
            for r in 1..self.len() {
                self.push(sim, r, &air, dh);
            }
            for _ in 0..3 {
                self.tie(&mut sim.p);
            }
        }
    }
    /// Schwung, Welle, Wind und Rückstellkraft für einen Punkt
    fn push(&self, sim: &mut SheetSim, r: usize, air: &Air, dh: f32) {
        let x = r as f32 / (self.len() - 1) as f32;
        let v = (sim.p[r] - sim.old[r]) * (1.0 - 3.0 * dh);
        let w = air.time * 2.6 - r as f32 * 0.85 + air.nr * 1.9;
        let wave = self.at.0 * Vec3::new(w.sin(), (w * 0.8 + 1.0).cos() * 0.7, 0.0) * (3.2 * x * self.scale);
        let hold = (self.goal(r) - sim.p[r]) * (26.0 * (1.0 - x) * (1.0 - x) + 1.6);
        let next = sim.p[r] + v + (hold + wave + air.wind * 0.8 - Vec3::Y * 1.2) * dh * dh;
        sim.old[r] = sim.p[r];
        sim.p[r] = next;
    }
    /// Abstände der Punkte halten
    fn tie(&self, p: &mut [Vec3]) {
        for r in 1..self.len() {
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
    fn write(&self, p: &[Vec3], global: &mut [(Quat, Vec3)]) {
        let mut q = self.at.0;
        for (r, b) in self.bones.iter().enumerate() {
            let (d, d0) = (p[r + 1] - p[r], q * (self.rest(r + 1) - self.rest(r)));
            q = Quat::from_rotation_arc(d0.normalize_or(Vec3::Z), d.normalize_or(Vec3::Z)) * q;
            global[*b] = (q.normalize(), p[r]);
        }
    }
}
