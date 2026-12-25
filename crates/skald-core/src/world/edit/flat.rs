use super::{super::World, follow::Follow, plan::hash};
use crate::{
    flat::{Eye2, Guest, Placed},
    scene::{
        SceneDesc,
        flat2d::{Pool, tiles::MapDesc},
    },
};
use anyhow::{Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashSet};

struct Map {
    key: u64,
    count: usize,
    guests: Vec<Guest>,
}
#[derive(Default)]
pub(super) struct Flat {
    canvas: u64,
    layers: u64,
    water: u64,
    joints: u64,
    all_maps: u64,
    maps: Vec<Map>,
    again: bool,
    guests: Vec<u32>,
    from: u64,
}
impl Flat {
    pub fn adopt(w: &World, own: &HashSet<u32>) -> Self {
        let Some(d) = &w.scene.flat else { return Self::default() };
        Self {
            canvas: hash(&d.canvas),
            layers: hash(&d.layers),
            water: hash(&(&d.pools, &d.airs)),
            joints: hash(&d.joints),
            all_maps: maps(&w.scene, &d.maps),
            guests: w.entities.iter().map(|e| e.id).filter(|id| !own.contains(id)).collect(),
            ..Default::default()
        }
    }
}
fn maps(s: &SceneDesc, all: &[MapDesc]) -> u64 {
    let names = all.iter().flat_map(|m| m.things.values());
    hash(&(all, names.map(|n| s.prefabs.get(n)).collect::<Vec<_>>()))
}
impl World {
    pub fn retile(&mut self, f: &mut Follow, files: &BTreeSet<String>) -> Result<()> {
        if files.is_empty() {
            return Ok(());
        }
        let (new, done) = self.shelf.retile(files);
        f.flat.again |= new;
        done
    }
    pub(super) fn follow_canvas(&mut self, f: &mut Flat) {
        let (Some(d), Some(p)) = (&self.scene.flat, &mut self.flat) else { return };
        let canvas = hash(&d.canvas);
        if canvas != f.canvas {
            f.canvas = canvas;
            f.again |= p.desc.canvas.texels != d.canvas.texels;
            p.desc.canvas = d.canvas.clone();
            p.space.set_gravity(d.canvas.gravity);
            p.eye = Eye2::new(&d.canvas);
            self.cam = p.eye.camera(&d.canvas);
        }
        let layers = hash(&d.layers);
        if layers != f.layers {
            (f.layers, f.again) = (layers, true);
            p.desc.layers = d.layers.clone();
            for e in &mut self.entities {
                if let Some(s) = &mut e.sprite {
                    s.layer = p.desc.layer(&s.desc.layer).unwrap_or(0);
                }
            }
        }
        let water = hash(&(&d.pools, &d.airs));
        if water != f.water {
            f.water = water;
            (p.desc.pools, p.desc.airs) = (d.pools.clone(), d.airs.clone());
            p.pools = d.pools.iter().map(Pool::new).collect();
        }
    }
    pub(super) fn follow_maps(&mut self, f: &mut Flat, bad: &mut Option<Error>) {
        let Some(d) = self.scene.flat.clone().filter(|_| self.flat.is_some()) else { return };
        let maps = maps(&self.scene, &d.maps);
        if maps != f.all_maps || f.again {
            self.lay_again(f, &d.maps, bad);
            (f.all_maps, f.again) = (maps, false);
        }
        self.follow_guests(f, bad);
        let joints = hash(&d.joints);
        let Some(p) = &mut self.flat else { return };
        if joints != f.joints || p.space.joined() != d.joints.len() {
            f.joints = joints;
            p.desc.joints = d.joints.clone();
            p.space.part();
            for j in &d.joints {
                if let Err(e) = self.join2(j) {
                    bad.get_or_insert(e.context("[[link]]"));
                }
            }
        }
    }
    fn lay_again(&mut self, f: &mut Flat, new: &[MapDesc], bad: &mut Option<Error>) {
        let Some(p) = &mut self.flat else { return };
        p.desc.maps = new.to_vec();
        let mut left = std::mem::take(&mut p.stage.maps).into_iter();
        let mut had: Vec<(u64, Vec<Placed>, Vec<Guest>)> = vec![];
        for m in f.maps.drain(..) {
            had.push((m.key, left.by_ref().take(m.count).collect(), m.guests));
        }
        for (i, d) in new.iter().enumerate() {
            let (mut key, first) = (hash(d), p.stage.maps.len());
            let same = had.iter().position(|h| h.0 == key && !f.again);
            let guests = match same.map(|k| had.swap_remove(k)) {
                Some((_, placed, guests)) => {
                    p.stage.maps.extend(placed);
                    guests
                }
                None => p.lay(d).unwrap_or_else(|e| {
                    bad.get_or_insert(e.context(format!("[[map]] no. {}", i + 1)));
                    key = 0;
                    vec![]
                }),
            };
            f.maps.push(Map { key, count: p.stage.maps.len() - first, guests });
        }
        p.stage.forget();
        p.renew();
    }
    fn follow_guests(&mut self, f: &mut Flat, bad: &mut Option<Error>) {
        if f.maps.is_empty() && !f.guests.is_empty() && self.scene.flat.as_ref().is_some_and(|d| !d.maps.is_empty()) {
            return;
        }
        let all: Vec<Guest> = f.maps.iter().flat_map(|m| m.guests.iter().cloned()).collect();
        let kinds: BTreeMap<&String, _> = all.iter().map(|g| (&g.0, self.scene.prefabs.get(&g.0))).collect();
        let from = if all.is_empty() { 0 } else { hash(&(&all, &kinds)) };
        if from == f.from && (from != 0 || f.guests.is_empty()) {
            return;
        }
        f.from = from;
        self.remove_all(&std::mem::take(&mut f.guests));
        let first = self.next;
        if let Err(e) = self.host(all, |_, _| {}) {
            bad.get_or_insert(e);
        }
        f.guests = (first..self.next).collect();
    }
}
