mod blast;
mod collapse;
mod crack;
mod debris;
mod gape;
mod guests;
mod judge;
mod load;
mod share;
mod start;
mod tape;
mod truss;

pub use crack::Smash;
use crack::Tear;
pub(crate) use gape::{hurt_of, levels};
pub use judge::{Prop, Verdict, judge};
pub use share::Broken;
pub use tape::{Block, Lie};

use crate::{assets::ShardNames, phys::Shells};
use glam::{Mat4, Quat, Vec3};
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};
use skald_asset::shatter::{Bond, Grade, Shards, Stuff};
use skald_render::Instance;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

#[derive(Clone, Default)]
pub struct Wrecks {
    pub kinds: BTreeMap<String, Arc<Shards>>,
    shells: BTreeMap<String, Arc<Shells>>,
    pub list: BTreeMap<u32, Wreck>,
    pub(crate) dents: BTreeMap<u32, Vec<f32>>,
}
#[derive(Clone)]
pub struct Wreck {
    pub shards: Arc<Shards>,
    pub model: String,
    pub scale: Vec3,
    chips: Vec<Chip>,
    bonds: Vec<Bind>,
    clumps: Vec<Lump>,
    kind: u16,
    busy: u32,
    slick: f32,
    lift: Vec<f32>,
    creaked: f64,
    truss: truss::Truss,
    fall: collapse::Fall,
}
#[derive(Clone, Debug)]
struct Chip {
    body: ColliderHandle,
    lump: u32,
    mass: f32,
    anchor: bool,
}
const NONE: u32 = u32::MAX;
const SINK: f32 = 0.8;
#[derive(Clone, Copy, Debug)]
struct Bind {
    of: u32,
    hurt: f32,
}
#[derive(Clone, Debug)]
struct Lump {
    body: RigidBodyHandle,
    fixed: bool,
    at: (Vec3, Quat),
    prev: (Vec3, Quat),
    count: u32,
    calm: f32,
    fade: f32,
    born: f64,
    wait: f32,
    dead: bool,
    laid: bool,
}

struct Grip {
    reach: f32,
    least: f32,
}
fn grip(s: &Shards) -> Grip {
    let reach = [0.24, 0.3, 0.7, 1.1, 0.2][s.kind as usize];
    let mean = s.bonds.iter().map(|b| b.area).sum::<f32>() / s.bonds.len().max(1) as f32;
    Grip { reach, least: mean * 0.4 }
}
fn firm(g: &Grade) -> (f32, f32) {
    let (tough, pull) = match g.kind {
        Stuff::Stone => (2600.0, 26e3),
        Stuff::Wood => (7500.0, 260e3),
        Stuff::Clay => (1300.0, 90e3),
        Stuff::Glass => (500.0, 70e3),
        Stuff::Metal => (45000.0, 4e6),
    };
    (tough * g.strength, pull * g.strength)
}
fn weaker(s: &Shards, b: &Bond) -> Grade {
    let (x, y) = (s.grade(b.a as usize), s.grade(b.b as usize));
    if firm(&y).0 < firm(&x).0 { y } else { x }
}
fn holds(s: &Shards, b: &Bond) -> (f32, f32) {
    let ((tough, pull), k) = (firm(&weaker(s, b)), fibre(b));
    (tough * k, pull * k)
}
fn fibre(b: &Bond) -> f32 {
    let across = b.dir.dot(b.grain);
    if b.grain == Vec3::ZERO { 1.0 } else { 0.45 + 1.55 * across * across }
}
fn stuff_name(k: Stuff) -> &'static str {
    ["stone", "wood", "clay", "glass", "metal"][k as usize]
}

impl Wreck {
    pub(in crate::world) fn is_there(&self) -> bool {
        self.clumps.iter().any(|l| !l.dead)
    }
    pub fn standing(&self) -> f32 {
        let n = self.chips.iter().filter(|c| self.lump(c).is_some_and(|l| l.fixed)).count();
        n as f32 / self.chips.len().max(1) as f32
    }
    fn lump(&self, c: &Chip) -> Option<&Lump> {
        self.clumps.get(c.lump as usize)
    }
    pub fn left(&self) -> usize {
        self.chips.iter().filter(|c| c.lump != NONE).count()
    }
    fn spot(&self, k: usize) -> Vec3 {
        let s = &self.shards.pieces[k];
        self.lump(&self.chips[k]).map_or(Vec3::ZERO, |l| l.at.0 + l.at.1 * (s.mid * self.scale))
    }
    fn bond_at(&self, b: &Bind) -> Vec3 {
        let b = &self.shards.bonds[b.of as usize];
        let l = self.lump(&self.chips[b.a as usize]);
        l.map_or(Vec3::ZERO, |l| l.at.0 + l.at.1 * (b.at * self.scale))
    }
    fn tear(&self, b: &Bind) -> Tear {
        let of = &self.shards.bonds[b.of as usize];
        Tear { at: self.bond_at(b), area: self.area(b.of), kind: weaker(&self.shards, of).kind }
    }
    fn turn(&self, b: &Bind) -> Quat {
        let b = &self.shards.bonds[b.of as usize];
        self.lump(&self.chips[b.a as usize]).map_or(Quat::IDENTITY, |l| l.at.1)
    }
    fn area(&self, of: u32) -> f32 {
        self.shards.bonds[of as usize].area * (self.scale.x * self.scale.y * self.scale.z).powf(2.0 / 3.0)
    }
    pub fn carry(&self, p: Vec3) -> Option<Vec3> {
        let far = |k: &usize| (self.shards.pieces[*k].mid * self.scale).distance_squared(p);
        let k = (0..self.chips.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        self.lump(&self.chips[k]).map(|l| l.at.0 + l.at.1 * p)
    }
    pub fn places(&self) -> Vec<Vec3> {
        (0..self.chips.len()).filter(|k| self.chips[*k].lump != NONE).map(|k| self.spot(k)).collect()
    }
    pub fn nearest(&self, p: Vec3) -> Option<Vec3> {
        let all = (0..self.chips.len()).filter(|k| self.chips[*k].lump != NONE).map(|k| self.spot(k));
        all.min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
    }
    pub fn show(&self, mesh: &HashMap<String, u32>, like: &Instance, out: &mut Vec<Instance>) {
        let mut names = ShardNames::new(&self.model);
        let gapes = gape::gapes(&self.shards, self.bonds.iter().map(|b| (b.of, b.hurt)));
        for (k, c) in self.chips.iter().enumerate() {
            let Some(l) = self.lump(c).filter(|l| !l.dead) else { continue };
            let Some(&m) = mesh.get(names.of(k)) else { continue };
            let mid = self.shards.pieces[k].mid * self.scale;
            let gape = gapes.get(k).map(|g| g.at());
            let sunk = Vec3::Y * (l.fade * l.fade * self.shards.pieces[k].radius * self.scale.y * SINK);
            let at = |(p, q): (Vec3, Quat)| {
                let p = p - sunk;
                let at = Mat4::from_scale_rotation_translation(self.scale, q, p + q * mid);
                gape.map_or(at, |g| at * g)
            };
            let mut i = Instance { mesh: m, xform: at(l.at), prev: at(l.prev), ..like.clone() };
            i.dissolve = like.dissolve.max(l.fade);
            if !l.fixed {
                i.variation = (like.variation + (k as f32 * 0.618).fract()).fract();
            }
            i.decals = gape::stuck(&like.decals, &self.shards.pieces[k]);
            i.rt = like.rt && self.shards.pieces[k].radius * self.scale.max_element() > 0.06;
            out.push(i);
        }
    }
}
