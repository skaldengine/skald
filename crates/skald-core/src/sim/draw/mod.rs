//! Alles, was handelt, ins Bild stellen: je Ding eine Kopie eines Modells, Gehende in der Pose, die zu ihrer Strecke
//! passt. Orte werden hier aus dem Weg gerechnet, nicht in jedem Schritt der Simulation.
use super::{Living, look::Look};
use crate::world::World;
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use skald_render::Instance;
use skald_sim::{
    Table,
    flow::{PACE, WAS_X, WAS_Z},
    table::{AGE, HEADING, X, Z},
    town::{Town, col::*},
};
use skald_work::gather;
use std::collections::HashMap;

type Mesh<'a> = &'a HashMap<String, u32>;

/// Posen eines Aussehens als Nummern von Netzen
struct Pose<'a> {
    look: &'a Look,
    model: Vec<u32>,
    walk: Vec<u32>,
    idle: Vec<u32>,
    load: Vec<u32>,
}
impl<'a> Pose<'a> {
    fn new(l: &'a Look, mesh: Mesh) -> Self {
        let get = |v: &[String]| v.iter().filter_map(|n| mesh.get(n).copied()).collect();
        Self { look: l, model: get(&l.model), walk: get(&l.walk), idle: get(&l.idle), load: get(&l.load) }
    }
    /// Netz nach `way` Metern oder `time` Sekunden
    fn at(&self, way: Option<f32>, time: f32, loaded: bool) -> Option<u32> {
        let d = &self.look.desc;
        let of =
            |v: &[u32], k: f32| (!v.is_empty()).then(|| v[(k.rem_euclid(1.0) * v.len() as f32) as usize % v.len()]);
        let walk = if loaded && !self.load.is_empty() { &self.load } else { &self.walk };
        let step = way.and_then(|w| of(walk, w / if d.stride > 0.0 { d.stride } else { 1.4 }));
        let rest = || of(&self.idle, time / if d.idle_time > 0.0 { d.idle_time } else { 3.0 });
        step.or_else(rest).or_else(|| of(&self.model, 0.0)).or_else(|| of(walk, 0.0))
    }
}
/// Wo etwas steht
struct Stand {
    mesh: u32,
    id: u64,
    now: (Vec3, f32),
    was: (Vec3, f32),
    size: f32,
    luck: u32,
    near: bool,
}
/// So viele Zeilen sieht ein Kern am Stück durch
pub(super) const GRAIN: usize = 512;
/// So weit werfen kleine Dinge Schatten
pub(super) const SHADE: f32 = 110.0;

/// Ein Mensch, wie er aussieht
pub(super) struct Figure {
    /// Platz unter den Erwachsenen, dahinter unter den Kindern
    pub look: usize,
    pub luck: u32,
    pub size: f32,
}
impl Figure {
    /// Nicht alle treten zugleich auf: so viele Meter voraus
    pub fn lag(&self) -> f32 {
        (self.luck >> 12 & 63) as f32 * 0.03
    }
}
/// Zufall eines Dings ohne eigenen
pub(super) fn luck(row: usize) -> u32 {
    (row as u32).wrapping_mul(0x9E37_79B1)
}
impl Living {
    pub(crate) fn instances(&self, w: &World, mesh: Mesh, out: &mut Vec<Instance>) {
        let part = self.sim.clock.part();
        for (k, look) in self.sim.kinds.iter().zip(&self.looks.kinds) {
            if let Some(l) = look {
                self.kind(w, &Pose::new(l, mesh), k.table, part, out);
            }
        }
        let Some(t) = &self.sim.town else { return };
        self.bridges.draw(mesh, out);
        self.houses(w, t, mesh, out);
        self.people(w, t, mesh, part, out);
        self.wagons(w, t, mesh, part, out);
        self.preview(w, t, mesh, out);
    }
    fn put(&self, look: &Look, s: Stand) -> Instance {
        let d = &look.desc;
        let at = |(p, yaw): (Vec3, f32)| {
            let q = Quat::from_euler(EulerRot::YXZ, (yaw + d.turn).to_radians(), 0.0, 0.0);
            Mat4::from_scale_rotation_translation(Vec3::splat(s.size), q, p + Vec3::Y * d.height)
        };
        let mut i = Instance::new(s.mesh, at(s.now));
        i.prev = at(s.was);
        i.variation = Self::shade(s.luck);
        if let Some(t) = look.tint(s.luck) {
            i.tint = [t[0], t[1], t[2], 1.0];
        }
        i.paint = look.dress(s.luck).map(|k| look.paints[k].clone());
        if self.marked.contains(&s.id) {
            i.glow = 2.0;
        }
        // Schatten wirft, was nah genug ist, damit man ihn sieht. Weiter weg kostet es nur
        i.rt = s.near;
        i
    }
    pub(super) fn shade(luck: u32) -> f32 {
        (luck >> 8 & 1023) as f32 / 1023.0
    }
    /// Aussehen, Zufall und Größe eines Menschen
    pub(super) fn figure(&self, p: &Table, r: usize) -> Figure {
        let (big, small) = (self.looks.people.len(), self.looks.children.len());
        let (age, luck) = (p.f(AGE)[r], p.u(LUCK)[r]);
        let k = luck as usize;
        let look = if age < 14.0 && small > 0 { big + k % small } else { k % big };
        // Kinder ohne eigenes Modell sind kleine Erwachsene
        let grown = if age < 17.0 && (small == 0 || age >= 14.0) { 0.45 + 0.55 * (age / 17.0) } else { 1.0 };
        let size = Self::size(&self.looks.figure(look).desc, luck.rotate_left(9)) * grown.max(0.5);
        Figure { look, luck, size }
    }
    pub(super) fn size(d: &skald_sim::desc::LookDesc, luck: u32) -> f32 {
        let [a, b] = d.size.unwrap_or([1.0, 1.0]);
        a + (b - a) * (luck >> 18 & 255) as f32 / 255.0
    }
    fn kind(&self, w: &World, p: &Pose, table: usize, part: f32, out: &mut Vec<Instance>) {
        let t: &Table = &self.sim.stage.tables[table];
        let moves = t.cols.get(WAS_X).is_some_and(|c| c.name == "was_x");
        let (x, z, yaw) = (t.f(X), t.f(Z), t.f(HEADING));
        let (eye, far) = (w.cam.pos, if p.look.desc.far > 0.0 { p.look.desc.far } else { 1e9 });
        let back = (part - self.moved).max(0.0);
        let far_off = self.far.holds(table);
        let one = |r: usize| -> Option<Instance> {
            let now = Vec2::new(x[r], z[r]);
            if !t.is_live(r)
                || far_off.get(r) == Some(&true)
                || now.distance_squared(Vec2::new(eye.x, eye.z)) > far * far
            {
                return None;
            }
            let was = if moves { Vec2::new(t.f(WAS_X)[r], t.f(WAS_Z)[r]) } else { now };
            let high = |p: Vec2| Vec3::new(p.x, w.ground(p.x, p.y), p.y);
            let luck = luck(r);
            let walked = moves.then(|| t.f(PACE)[r] - was.distance(now) * (1.0 - part));
            let runs = moves && was.distance_squared(now) > 1e-5;
            let mesh = p.at(walked.filter(|_| runs), w.time + (luck >> 20) as f32 * 0.01, false)?;
            let id = super::code(table, t.id(r));
            let size = Self::size(&p.look.desc, luck);
            let (now, was) = ((high(was.lerp(now, part)), yaw[r]), (high(was.lerp(now, back)), yaw[r]));
            let near = now.0.distance_squared(eye) < SHADE * SHADE;
            Some(self.put(p.look, Stand { mesh, id, now, was, size, luck, near }))
        };
        out.append(&mut gather(t.rows(), GRAIN, |r, out| out.extend(r.filter_map(one))));
    }
    fn houses(&self, w: &World, t: &Town, mesh: Mesh, out: &mut Vec<Instance>) {
        let h = &self.sim.stage.tables[HOUSES];
        let looks: Vec<Vec<u32>> = t.list.works.iter().map(|k| ids(&k.desc.looks, mesh)).collect();
        let one = |r: usize| {
            let all = &looks[h.u(KIND)[r] as usize];
            let m = all.get(h.u(LOOK)[r] as usize % all.len().max(1))?;
            let mut i = Instance::new(*m, self.house_at(w, Vec2::new(h.f(X)[r], h.f(Z)[r]), h.f(HEADING)[r]));
            i.variation = (h.u(LOOK)[r] >> 8 & 1023) as f32 / 1023.0;
            i.id = 0;
            let burnt = h.f(DAMAGE)[r];
            i.tint = [0.08, 0.07, 0.06, burnt.min(0.9)];
            if t.list.works[h.u(KIND)[r] as usize].desc.lights {
                i.glow = self.lit(t, r);
            }
            if self.marked.contains(&super::code(HOUSES, h.id(r))) {
                (i.glow, i.tint) = (1.6, [1.0, 0.85, 0.5, 0.35]);
            }
            if let Some(c) = self.tone(r) {
                i.tint = [c[0], c[1], c[2], 0.75];
            }
            Some(i)
        };
        out.append(&mut gather(h.rows(), GRAIN, |r, out| out.extend(r.filter(|r| h.is_live(*r)).filter_map(one))));
    }
    /// Licht in den Fenstern: wenn es dunkel ist und jemand wach. Nicht alle machen es zugleich an
    fn lit(&self, t: &Town, house: usize) -> f32 {
        let (hour, p) = (self.sim.clock.hour(), &self.sim.stage.tables[PEOPLE]);
        let own = luck(house) >> 24;
        let late = own as f32 / 255.0 * 0.9;
        let dark = hour > 18.4 + late || hour < 6.2 + late;
        (dark && t.inside[house].iter().any(|r| p.u(DOING)[*r as usize] != SLEEPS)) as u32 as f32
    }
    fn house_at(&self, w: &World, p: Vec2, yaw: f32) -> Mat4 {
        let q = Quat::from_rotation_y(yaw.to_radians());
        Mat4::from_rotation_translation(q, Vec3::new(p.x, w.ground(p.x, p.y), p.y))
    }
    /// Das Haus, das man gerade setzen will
    fn preview(&self, w: &World, t: &Town, mesh: Mesh, out: &mut Vec<Instance>) {
        let Some(g) = &self.ghost else { return };
        let all = ids(&t.list.works[g.kind].desc.looks, mesh);
        let Some(m) = all.first() else { return };
        let mut i = Instance::new(*m, self.house_at(w, g.at, g.yaw));
        i.tint = if g.ok { [0.35, 0.9, 0.4, 0.7] } else { [1.0, 0.25, 0.15, 0.8] };
        i.dissolve = 0.35;
        i.rt = false;
        out.push(i);
    }
    fn people(&self, w: &World, t: &Town, mesh: Mesh, part: f32, out: &mut Vec<Instance>) {
        if self.looks.people.is_empty() {
            return;
        }
        let poses: Vec<Pose> =
            self.looks.people.iter().chain(&self.looks.children).map(|l| Pose::new(l, mesh)).collect();
        let (stage, eye) = (&self.sim.stage, Vec2::new(w.cam.pos.x, w.cam.pos.z));
        let p = &stage.tables[PEOPLE];
        let far_off = self.far.holds(PEOPLE);
        let far = |l: &Look| if l.desc.far > 0.0 { l.desc.far } else { 1e9 };
        let walks = |r: usize| -> Option<Instance> {
            let edge = p.u(EDGE)[r];
            if !p.is_live(r) || edge == 0 || far_off.get(r) == Some(&true) {
                return None;
            }
            let f = self.figure(p, r);
            let pose = &poses[f.look];
            let (a, d, way) = t.walker(stage, r, part)?;
            if a.distance_squared(eye) > far(pose.look).powi(2) {
                return None;
            }
            let (b, e, _) = t.walker(stage, r, part - self.moved)?;
            let m = pose.at(Some(way + f.lag()), 0.0, p.u(DOING)[r] == SHOPS)?;
            let high = |p: Vec2| {
                let y = self.bridges.under(&self.sim, edge, p).unwrap_or_else(|| w.ground(p.x, p.y));
                Vec3::new(p.x, y, p.y)
            };
            let (now, was) = ((high(a), turn(d)), (high(b), turn(e)));
            let (id, near) = (super::code(PEOPLE, p.id(r)), now.0.distance_squared(w.cam.pos) < SHADE * SHADE);
            Some(self.put(pose.look, Stand { mesh: m, id, now, was, size: f.size, luck: f.luck, near }))
        };
        out.append(&mut gather(p.rows(), GRAIN, |r, out| out.extend(r.filter_map(walks))));
        // Wer irgendwo ist und draußen steht
        let h = &stage.tables[HOUSES];
        let outside = |k: usize| -> Vec<Instance> {
            let mut v = vec![];
            let desc = &t.works(stage, k).desc;
            let mid = Vec2::new(h.f(X)[k], h.f(Z)[k]);
            if desc.spots.is_empty() || mid.distance_squared(eye) > 300.0 * 300.0 {
                return v;
            }
            let q = Mat4::from_rotation_y(h.f(HEADING)[k].to_radians());
            let there = t.inside[k].iter().filter(|r| ![AT_HOME, SLEEPS, ILL].contains(&p.u(DOING)[**r as usize]));
            for (s, r) in desc.spots.iter().zip(there) {
                let Figure { look, luck, size } = self.figure(p, *r as usize);
                let pose = &poses[look];
                let o = q.transform_vector3(Vec3::new(s[0], 0.0, s[1]));
                let at = Vec3::new(mid.x + o.x, w.ground(mid.x + o.x, mid.y + o.z), mid.y + o.z);
                let yaw = h.f(HEADING)[k] + s[2] + ((luck >> 6 & 31) as f32 - 15.0);
                let Some(m) = pose.at(None, w.time + (luck >> 10 & 255) as f32 * 0.1, false) else { continue };
                let id = super::code(PEOPLE, p.id(*r as usize));
                let near = at.distance_squared(w.cam.pos) < SHADE * SHADE;
                v.push(self.put(pose.look, Stand { mesh: m, id, now: (at, yaw), was: (at, yaw), size, luck, near }));
            }
            v
        };
        let live = |k: &usize| h.is_live(*k);
        out.append(&mut gather(h.rows(), GRAIN / 8, |r, out| out.extend(r.filter(live).flat_map(outside))));
    }
    fn wagons(&self, w: &World, t: &Town, mesh: Mesh, part: f32, out: &mut Vec<Instance>) {
        let Some(l) = &self.looks.cart else { return };
        let (pose, c) = (Pose::new(l, mesh), &self.sim.stage.tables[CARTS]);
        // Beide Male stehen dieselben Karren in derselben Reihe
        let was = t.wagons(&self.sim.stage, part - self.moved);
        let now = t.wagons(&self.sim.stage, part);
        let one = |((r, p, d, way), (_, q, e, _)): ((u32, Vec2, Vec2, f32), (u32, Vec2, Vec2, f32))| {
            let loaded = c.u(TASK)[r as usize] == BRING;
            let m = pose.at(Some(way), 0.0, loaded)?;
            let edge = c.u(EDGE)[r as usize];
            let high = |p: Vec2| {
                let y = self.bridges.under(&self.sim, edge, p).unwrap_or_else(|| w.ground(p.x, p.y));
                Vec3::new(p.x, y, p.y)
            };
            let (now, was) = ((high(p), turn(d)), (high(q), turn(e)));
            let luck = luck(r as usize);
            let id = super::code(CARTS, c.id(r as usize));
            let (size, near) = (Self::size(&l.desc, luck), now.0.distance_squared(w.cam.pos) < (2.0 * SHADE).powi(2));
            let mut i = self.put(l, Stand { mesh: m, id, now, was, size, luck, near });
            i.xform = tilt(w, i.xform, p, d);
            i.prev = tilt(w, i.prev, q, e);
            Some(i)
        };
        let len = now.len().min(was.len());
        out.append(&mut gather(len, GRAIN / 2, |r, out| out.extend(r.filter_map(|k| one((now[k], was[k]))))));
    }
}
fn ids(v: &[String], mesh: Mesh) -> Vec<u32> {
    v.iter().filter_map(|n| mesh.get(n).copied()).collect()
}
pub(super) fn turn(d: Vec2) -> f32 {
    (-d.x).atan2(-d.y).to_degrees()
}
/// Karren folgen der Steigung des Weges
fn tilt(w: &World, m: Mat4, p: Vec2, d: Vec2) -> Mat4 {
    let (a, b) = (p + d * 1.2, p - d * 1.2);
    let up = ((w.ground(a.x, a.y) - w.ground(b.x, b.y)) / 2.4).atan();
    m * Mat4::from_rotation_x(up)
}
