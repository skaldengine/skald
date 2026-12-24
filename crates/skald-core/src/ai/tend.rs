//! Das Netz nachziehen, wenn sich die Welt ändert: Kacheln merken, Ruhe abwarten, nebenher bauen, nach einer festen
//! Zahl von Bildern einsetzen. So verläuft jeder Lauf gleich, egal wie schnell der Rechner ist.
use super::{
    Nav,
    bake::{Made, Quarry, Want},
    keep::Work,
};
use crate::{
    assets::Height,
    world::{Grove, World, is_plant},
};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::sync::Arc;

/// So viele Bilder muss an einer Stelle Ruhe sein
pub(super) const CALM: u32 = 12;
/// So viele Kacheln auf einmal
const BATCH: usize = 12;
/// Wandert das Netz mit, muss es schneller gehen: So viele Threads teilen sich einen Schwung
const LANES: usize = 3;

/// Kacheln im Bau
#[derive(Clone)]
pub(super) struct Job {
    work: Work<Vec<Made>>,
    age: u32,
    /// Nach so vielen Bildern kommen sie ins Netz
    due: u32,
}
/// Kacheln bauen, auf so vielen Threads
fn make(q: &Quarry, all: &[Want], lanes: usize) -> Vec<Made> {
    let some = |all: &[Want]| all.iter().map(|k| q.make(*k)).collect::<Vec<_>>();
    if lanes < 2 {
        return some(all);
    }
    std::thread::scope(|s| {
        let parts = all.chunks(all.len().div_ceil(lanes).max(1));
        let runs: Vec<_> = parts.map(|part| s.spawn(move || some(part))).collect();
        runs.into_iter().flat_map(|r| r.join().unwrap_or_default()).collect()
    })
}
impl Nav {
    /// Einmal je Bild. `now`: nichts aufschieben
    pub(crate) fn tend(&mut self, w: &mut World, now: bool) {
        self.notice(w);
        self.travel(w, now);
        if let Some(sky) = &mut self.sky {
            sky.tend(w, now, self.grove.as_deref());
        }
        self.renew_covers(w, if now { usize::MAX } else { 1 });
        if let Some(j) = &mut self.job {
            j.age += 1;
            if j.age < j.due && !now {
                return;
            }
            let made = self.job.take().unwrap().work.get().clone();
            self.install(made);
        }
        self.dirty.values_mut().for_each(|n| *n += 1);
        if now {
            // Rechnen alle alles, müssen auch alle dieselben Kacheln haben
            let own = self.roam.as_ref().filter(|_| !w.others.everywhere);
            let soon = own.map_or(f32::MAX, |r| r.soon());
            let all = self.pick(w, |_, far| far <= soon, usize::MAX);
            if !all.is_empty() {
                let q = self.quarry(w);
                self.install(all.into_par_iter().map(|k| q.make(k)).collect());
                self.renew_covers(w, usize::MAX);
            }
        } else if self.dirty.values().any(|n| *n > CALM) {
            let all = self.pick(w, |n, _| n > CALM, BATCH);
            let lanes = if self.travels() { LANES } else { 1 };
            let (q, due) = (self.quarry(w), 6 + 3 * all.len().div_ceil(lanes) as u32);
            let work = move || make(&q, &all, lanes);
            match Work::start("navigation", work) {
                Ok(work) => self.job = Some(Job { work, age: 0, due }),
                Err(e) => log::warn!("the navigation mesh cannot be updated: {e}"),
            }
        }
    }
    /// Kacheln aus der Liste nehmen, die der Kamera nächsten zuerst. `ready`: seit wie vielen Bildern dort Ruhe ist und
    /// wie weit es bis dorthin ist
    fn pick(&mut self, w: &World, ready: impl Fn(u32, f32) -> bool, most: usize) -> Vec<Want> {
        let size = self.nets[0].mesh.raster.size();
        let far = |t: &(i32, i32)| {
            let c = Vec3::new(t.0 as f32 + 0.5, 0.0, t.1 as f32 + 0.5) * size;
            let eye = if self.roam.is_some() && !w.others.everywhere { w.onlooker(c) } else { w.eye(Vec3::ZERO) };
            (c - eye).with_y(0.0).length()
        };
        let mut list: Vec<_> = self.dirty.iter().filter(|d| ready(*d.1, far(d.0))).map(|d| *d.0).collect();
        list.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
        list.truncate(most.min(list.len()));
        self.dirty.retain(|t, _| !list.contains(t));
        let had = |n: usize, t: (i32, i32)| self.keys.get(&(n, t)).copied().unwrap_or(0);
        list.iter().flat_map(|t| (0..self.nets.len()).map(|n| (n, *t, had(n, *t)))).collect()
    }
    /// Was hat sich seit dem letzten Bild geändert?
    fn notice(&mut self, w: &mut World) {
        for (id, low, high) in w.phys.take_touched() {
            // Die Stämme einer Landschaft kennt das Netz alle, auch bevor sie fest werden
            if is_plant(id) {
                continue;
            }
            if let Some(sky) = &mut self.sky {
                sky.touch(low, high);
            }
            // Figuren, Türen und Übersehenes ändern das Netz nicht. Entfernte Dinge kennt niemand mehr.
            let e = w.get(id);
            let skip = |n: &String| e.is_some_and(|e| *n == e.name || *n == e.model || e.tags.contains(n));
            if e.is_some_and(|e| e.char.is_some()) || self.doors.iter().any(|d| d.id == id) {
                continue;
            }
            if !self.desc.ignore.iter().any(skip) {
                self.stain(low, high);
            }
        }
        self.soak(w);
        if self.link_doors(w) {
            self.stain_doors(w);
        }
    }
    /// Zonen bringen Boden und Wasser mit und nehmen sie wieder. Nur dort ändern sich die Wege
    fn soak(&mut self, w: &World) {
        let mut areas: Vec<(Vec2, Vec2)> = vec![];
        let old = self.land.as_ref().map(Arc::as_ptr);
        if old != w.height.as_ref().map(Arc::as_ptr) {
            let or_flat = |h: &Option<Arc<Height>>| h.as_deref().unwrap_or(Height::flat()).clone();
            let all = or_flat(&self.land).changes(&or_flat(&w.height));
            areas.extend(all.unwrap_or(vec![(Vec2::splat(-1e6), Vec2::splat(1e6))]));
            (self.land, self.grove) = (w.height.clone(), Grove::new(w).map(Arc::new));
        }
        if !Arc::ptr_eq(&self.wet, &w.water) {
            // Das Wasser einer Landschaft zieht mit der Kamera um und ändert für das Netz nichts: Es kennt alles
            let near = w.scape.as_ref().map_or(vec![], |s| s.waters().to_vec());
            let (old, new) = (&self.wet.list, &w.water.list);
            let gone = old.iter().filter(|d| !new.contains(d));
            let all = new.iter().filter(|d| !old.contains(d)).chain(gone);
            areas.extend(all.filter(|d| !near.contains(d) && !self.lakes.contains(d)).map(|d| d.bed()));
            (self.wet, self.lakes) = (w.water.clone(), near);
        }
        for (lo, hi) in areas {
            let (lo, hi) = (Vec3::new(lo.x, -1e5, lo.y), Vec3::new(hi.x, 1e5, hi.y));
            if let Some(sky) = &mut self.sky {
                sky.touch(lo, hi);
            }
            self.stain(lo, hi);
        }
    }
    /// Alle Kacheln, in die dieser Quader reicht, müssen neu
    pub(crate) fn stain(&mut self, low: Vec3, high: Vec3) {
        let m = &self.nets[0].mesh;
        let rim = self.nets.iter().map(|n| skald_nav::rim(&n.desc.body(), &m.raster)).fold(0.0, f32::max);
        let (x, z) = ([low.x - rim, high.x + rim].map(|v| m.raster.tile(v)), [low.z - rim, high.z + rim]);
        let z = z.map(|v| m.raster.tile(v));
        if let Some(r) = &self.roam {
            let hit = |t: &&(i32, i32)| (x[0]..=x[1]).contains(&t.0) && (z[0]..=z[1]).contains(&t.1);
            for t in r.list.iter().filter(hit) {
                // Was noch niemand gebaut hat, muss nicht erst zur Ruhe kommen
                if self.keys.contains_key(&(0, *t)) || !self.dirty.contains_key(t) {
                    self.dirty.insert(*t, 0);
                }
            }
            return;
        }
        let Some((corner, size)) = m.frame() else { return };
        let clip = |v: i32, from: i32, n: i32| v.clamp(from, from + n - 1);
        let (x, z) = (x.map(|v| clip(v, corner.0, size.0)), z.map(|v| clip(v, corner.1, size.1)));
        for t in (x[0]..=x[1]).flat_map(|x| (z[0]..=z[1]).map(move |z| (x, z))) {
            self.dirty.insert(t, 0);
        }
    }
    /// Hier wuchs etwas Festes oder wächst wieder: Das ändert Wege am Boden und in der Luft
    pub(crate) fn regrow(&mut self, low: Vec3, high: Vec3) {
        if let Some(sky) = &mut self.sky {
            sky.touch(low, high);
        }
        self.stain(low, high);
    }
    /// Wartet noch etwas?
    pub fn busy(&self) -> bool {
        self.job.is_some() || !self.dirty.is_empty()
    }
}
