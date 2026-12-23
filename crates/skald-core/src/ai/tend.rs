//! Das Netz nachziehen, wenn sich die Welt ändert: Kacheln merken, Ruhe abwarten, nebenher bauen, nach einer festen
//! Zahl von Bildern einsetzen. So verläuft jeder Lauf gleich, egal wie schnell der Rechner ist.
use super::{
    Nav,
    bake::{Made, Want},
};
use crate::world::{Grove, World, is_plant};
use glam::Vec3;
use rayon::prelude::*;
use std::{sync::Arc, thread::JoinHandle};

/// So viele Bilder muss an einer Stelle Ruhe sein
const CALM: u32 = 12;
/// So viele Kacheln auf einmal
const BATCH: usize = 12;

/// Kacheln im Bau
pub(super) struct Job {
    work: JoinHandle<Vec<Made>>,
    age: u32,
    /// Nach so vielen Bildern kommen sie ins Netz
    due: u32,
}
impl Nav {
    /// Einmal je Bild. `now`: nichts aufschieben
    pub(crate) fn tend(&mut self, w: &mut World, now: bool) {
        self.notice(w);
        if let Some(sky) = &mut self.sky {
            sky.tend(w, now);
        }
        if let Some(j) = &mut self.job {
            j.age += 1;
            if j.age < j.due && !now {
                return;
            }
            let made = self.job.take().unwrap().work.join().unwrap_or_default();
            self.install(made);
        }
        self.dirty.values_mut().for_each(|n| *n += 1);
        if now {
            let all = self.pick(w, |_| true, usize::MAX);
            if !all.is_empty() {
                let q = self.quarry(w);
                self.install(all.into_par_iter().map(|k| q.make(k)).collect());
            }
        } else if self.dirty.values().any(|n| *n > CALM) {
            let all = self.pick(w, |n| n > CALM, BATCH);
            let (q, due) = (self.quarry(w), 6 + 3 * all.len() as u32);
            let work = move || all.into_iter().map(|k| q.make(k)).collect();
            match std::thread::Builder::new().name("navigation".into()).spawn(work) {
                Ok(work) => self.job = Some(Job { work, age: 0, due }),
                Err(e) => log::warn!("the navigation mesh cannot be updated: {e}"),
            }
        }
    }
    /// Kacheln aus der Liste nehmen, die der Kamera nächsten zuerst
    fn pick(&mut self, w: &World, ready: impl Fn(u32) -> bool, most: usize) -> Vec<Want> {
        let size = self.nets[0].mesh.raster.size();
        let far = |t: &(i32, i32)| {
            let c = Vec3::new(t.0 as f32 + 0.5, 0.0, t.1 as f32 + 0.5) * size;
            (c - w.eye(Vec3::ZERO)).with_y(0.0).length()
        };
        let mut list: Vec<_> = self.dirty.iter().filter(|d| ready(*d.1)).map(|d| *d.0).collect();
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
        let same = |a: &Option<Arc<crate::assets::Height>>, b: &Option<Arc<_>>| match (a, b) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        // Das Wasser einer Landschaft zieht mit der Kamera um und ändert für das Netz nichts
        let wet = Arc::ptr_eq(&self.wet, &w.water) || self.grove.as_ref().is_some_and(|g| g.country.waters.any());
        if !same(&self.land, &w.height) || !wet {
            if !same(&self.land, &w.height) {
                self.grove = Grove::new(w);
            }
            (self.land, self.wet) = (w.height.clone(), w.water.clone());
            self.stain(Vec3::splat(-1e6), Vec3::splat(1e6));
        }
        if self.link_doors(w) {
            self.stain_doors(w);
        }
    }
    /// Alle Kacheln, in die dieser Quader reicht, müssen neu
    pub(crate) fn stain(&mut self, low: Vec3, high: Vec3) {
        let m = &self.nets[0].mesh;
        let rim = self.nets.iter().map(|n| skald_nav::rim(&n.desc.body(), &m.raster)).fold(0.0, f32::max);
        let clip = |v: i32, from: i32, n: i32| v.clamp(from, from + n - 1);
        let (x, z) = (
            [low.x - rim, high.x + rim].map(|v| clip(m.raster.tile(v), m.corner.0, m.size.0)),
            [low.z - rim, high.z + rim].map(|v| clip(m.raster.tile(v), m.corner.1, m.size.1)),
        );
        for t in (x[0]..=x[1]).flat_map(|x| (z[0]..=z[1]).map(move |z| (x, z))) {
            self.dirty.insert(t, 0);
        }
    }
    /// Wartet noch etwas?
    pub fn busy(&self) -> bool {
        self.job.is_some() || !self.dirty.is_empty()
    }
}
