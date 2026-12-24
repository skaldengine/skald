//! Luftraum einer Szene: wo etwas Fliegendes hindurchpasst. Wird wie das Netz am Boden nebenher nachgezogen.
use super::keep::Work;
use crate::{
    assets::Height,
    phys::Rock,
    scene::AirSpace,
    world::{Grove, World, is_plant},
};
use glam::{Vec3, Vec3Swizzles};
use rayon::prelude::*;
use skald_nav::{Air, AirDesc, Chunk};
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

/// Stücke im Bau, seit wie vielen Bildern und nach wie vielen sie gelten
type Job = (Work<Vec<(usize, Arc<Chunk>)>>, u32, u32);

pub struct Sky {
    pub air: Air,
    dirty: BTreeMap<usize, u32>,
    job: Option<Job>,
    /// Abbild des Luftraums, wie er gerade ist, sobald jemand eins wollte
    shelf: OnceLock<Arc<Air>>,
}
/// Festgehaltener Stand
pub(super) struct Mark {
    air: Arc<Air>,
    dirty: BTreeMap<usize, u32>,
    job: Option<Job>,
}
/// Alles Feste, das in diesem Luftraum zählt. Stämme und Felsen einer Landschaft sind nur um Figuren fest, `grove` kennt
/// alle
fn solid(d: AirDesc, w: &World, grove: Option<Grove>) -> impl Fn(usize) -> Chunk + Send + Sync + 'static {
    let mut rocks = w.phys.rocks();
    rocks.retain(|r| !is_plant(r.id) && w.get(r.id).is_none_or(|e| e.char.is_none()));
    let height: Option<Arc<Height>> = w.height.clone();
    move |i| {
        let (low, high) = (d.corner(i) - d.radius, d.corner(i) + d.chunk() + d.radius);
        let near = |r: &&Rock| r.low.cmple(high).all() && r.high.cmpge(low).all();
        let grown = grove.as_ref().map_or(vec![], |g| g.rocks(low.xz(), high.xz()));
        let near: Vec<&Rock> = rocks.iter().chain(&grown).filter(near).collect();
        let ground = |x: f32, z: f32| height.as_ref().map_or(0.0, |h| h.at(x, z));
        d.build(i, &|m, h| {
            let probe = [(0.0, 0.0), (-h, -h), (h, -h), (-h, h), (h, h)];
            probe.iter().any(|(x, z)| ground(m.x + x, m.z + z) > m.y - h) || near.iter().any(|r| r.meets(m, h))
        })
    }
}
impl Sky {
    pub(super) fn new(d: AirSpace, w: &World, grove: Option<Grove>) -> Self {
        let d = AirDesc { radius: d.radius, cell: d.cell, low: d.low, high: d.high };
        let mut air = Air::new(d);
        let make = solid(d, w, grove);
        let all: Vec<Chunk> = (0..air.chunks()).into_par_iter().map(make).collect();
        all.into_iter().enumerate().for_each(|(i, c)| air.set(i, Arc::new(c)));
        Self { air, dirty: BTreeMap::new(), job: None, shelf: OnceLock::new() }
    }
    pub(super) fn keep(&self) -> Mark {
        let air = self.shelf.get_or_init(|| Arc::new(self.air.clone())).clone();
        Mark { air, dirty: self.dirty.clone(), job: self.job.clone() }
    }
    pub(super) fn go_back(&mut self, k: &Mark) {
        if !self.shelf.get().is_some_and(|s| Arc::ptr_eq(s, &k.air)) {
            self.air = (*k.air).clone();
            self.shelf = OnceLock::from(k.air.clone());
        }
        (self.dirty, self.job) = (k.dirty.clone(), k.job.clone());
    }
    fn install(&mut self, made: Vec<(usize, Arc<Chunk>)>) {
        self.shelf.take();
        made.into_iter().for_each(|(i, c)| self.air.set(i, c));
    }
    pub(super) fn touch(&mut self, low: Vec3, high: Vec3) {
        let (d, s) = (self.air.desc, self.air.desc.chunk());
        for i in 0..self.air.chunks() {
            let a = d.corner(i) - d.radius;
            if a.cmple(high).all() && (a + s + 2.0 * d.radius).cmpge(low).all() {
                self.dirty.insert(i, 0);
            }
        }
    }
    pub(super) fn tend(&mut self, w: &World, now: bool, grove: Option<&Grove>) {
        if let Some((_, age, due)) = &mut self.job {
            *age += 1;
            if *age < *due && !now {
                return;
            }
            let made = self.job.take().unwrap().0.get().clone();
            self.install(made);
        }
        self.dirty.values_mut().for_each(|n| *n += 1);
        let ready = self.dirty.iter().filter(|d| *d.1 > 15 || now).map(|d| *d.0);
        let list: Vec<usize> = ready.take(if now { usize::MAX } else { 4 }).collect();
        if list.is_empty() {
            return;
        }
        self.dirty.retain(|i, _| !list.contains(i));
        let make = solid(self.air.desc, w, grove.map(|g| g.now(w)));
        if now {
            self.install(list.into_par_iter().map(|i| (i, Arc::new(make(i)))).collect());
            return;
        }
        let due = 10 + 10 * list.len() as u32;
        match Work::start("air", move || list.into_iter().map(|i| (i, Arc::new(make(i)))).collect()) {
            Ok(work) => self.job = Some((work, 0, due)),
            Err(e) => log::warn!("the air space cannot be updated: {e}"),
        }
    }
}
