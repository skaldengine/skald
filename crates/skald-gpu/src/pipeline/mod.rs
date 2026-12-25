//! Alle Pipelines der Engine: anmelden, nachschlagen und bei geänderten Shadern ersetzen.
mod aside;
mod asks;
mod build;
mod cold;
mod desc;
mod make;
mod needs;
mod own;
mod rays;
mod shader;
mod stand_in;
#[cfg(test)]
mod tests;

pub use desc::{Blend, Kind, PipeDesc};
pub use own::{OWN, Own};
pub use rays::Rays;

use crate::Gpu;
use anyhow::{Result, anyhow};
use ash::vk;
use aside::Aside;
use build::Built;
use make::{Cache, Maker};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pipe(usize);

/// Woher die Shader kommen
#[derive(Clone)]
pub struct ShaderPaths {
    /// Eigene Shader des Spiels
    pub own: Arc<Own>,
    /// Ordner der Quelltexte
    pub src: PathBuf,
    /// Übersetzte Shader, die mit der Engine kommen. Wird nur gelesen
    pub ready: PathBuf,
    /// Ordner der hier übersetzten Shader
    pub spirv: PathBuf,
    /// Hier merkt sich der Treiber fertige Pipelines
    pub driver: PathBuf,
    pub slangc: PathBuf,
}

/// Alle Pipelines der Engine. Werden beim Start komplett gebaut, damit im Spiel nichts ruckelt,
/// und im Dev-Modus bei Shader-Änderungen einzeln ersetzt.
pub struct Pipelines {
    make: Maker,
    descs: Vec<PipeDesc>,
    raw: Vec<(u64, vk::Pipeline)>,
    /// Angemeldet, aber noch nicht gebraucht, siehe [`Self::later`]
    asleep: HashSet<usize>,
    aside: Aside,
    /// Shader-Tabellen der Strahlen-Pipelines
    rays: HashMap<usize, Rays>,
}

impl Drop for Pipelines {
    fn drop(&mut self) {
        let all = self.raw.iter().map(|r| r.1).filter(|p| *p != vk::Pipeline::null());
        all.for_each(|p| self.make.gpu.destroy_pipeline(p));
    }
}

impl Pipelines {
    pub fn new(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Result<Self> {
        let mut p = Self::none(gpu, paths);
        p.make.cache = Cache::read(gpu, &p.make.paths)?.into();
        Ok(p)
    }
    /// Platzhalter ohne eine einzige Pipeline
    pub fn none(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Self {
        Self {
            make: Maker { gpu: gpu.clone(), paths, cache: Cache::none(gpu).into() },
            descs: vec![],
            raw: vec![],
            asleep: HashSet::new(),
            aside: Aside::default(),
            rays: HashMap::new(),
        }
    }
    /// Zweimal dieselbe gibt es nicht: Ein geteilter Bildschirm meldet alle Schritte noch einmal an
    pub fn add(&mut self, d: PipeDesc) -> Pipe {
        if let Some(k) = self.descs.iter().position(|o| *o == d) {
            return Pipe(k);
        }
        self.descs.push(d);
        self.raw.push((0, vk::Pipeline::null()));
        Pipe(self.descs.len() - 1)
    }
    /// Eine, die nur manche Spiele brauchen: Gebaut wird sie erst mit [`Self::wake`]. Angemeldet ist sie trotzdem von Anfang
    /// an, denn `skald build` packt nur ein, was angemeldet ist
    pub fn later(&mut self, d: PipeDesc) -> Pipe {
        let n = self.descs.len();
        let p = self.add(d);
        if p.0 == n {
            self.asleep.insert(n);
        }
        p
    }
    pub fn resting<T>(&mut self, sleeps: impl Fn(&str) -> bool, register: impl FnOnce(&mut Self) -> T) -> T {
        let first = self.descs.len();
        let out = register(self);
        self.asleep.extend((first..self.descs.len()).filter(|i| sleeps(self.descs[*i].file)));
        out
    }
    /// Diese sicher auch, noch vor dem ersten Bild: Das nächste [`Self::refresh`] baut sie mit allen anderen
    pub fn soon(&mut self, all: impl Iterator<Item = Pipe>) {
        for p in all {
            self.asleep.remove(&p.0);
        }
    }
    /// Ab jetzt werden sie gebraucht. Beim ersten Mal baut das, alle nebeneinander, danach kostet es nichts
    pub fn wake(&mut self, all: impl Iterator<Item = Pipe>) -> Result<()> {
        let new: Vec<Pipe> = all.filter(|p| self.asleep.contains(&p.0)).collect();
        for p in &new {
            self.fetch(p.0)?;
            self.asleep.remove(&p.0);
        }
        let new: Vec<Pipe> = new.into_iter().filter(|p| !self.made(*p)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let r = self.refresh().map(drop);
        // Ging es schief, gibt es sie noch nicht, und niemand darf sie benutzen
        for p in new.into_iter().filter(|p| self.raw[p.0].1 == vk::Pipeline::null()) {
            self.asleep.insert(p.0);
        }
        r
    }
    pub fn compute(&mut self, file: &'static str, entry: &'static str) -> Pipe {
        self.add(PipeDesc::compute(file, entry))
    }
    pub fn count(&self) -> usize {
        self.descs.len() - self.asleep.len()
    }
    pub fn get(&self, p: Pipe) -> vk::Pipeline {
        self.raw[p.0].1
    }
    /// `None`: Die Karte kann keine Strahlen-Pipelines
    pub fn rays(&self, p: Pipe) -> Option<&Rays> {
        self.rays.get(&p.0)
    }

    /// Baut alles Neue oder Geänderte. Bei Fehlern bleibt der letzte funktionierende Stand aktiv.
    pub fn refresh(&mut self) -> Result<Vec<&'static str>> {
        let begin = Instant::now();
        let mut hashes: HashMap<String, u64> = HashMap::new();
        let mut todo: Vec<(usize, u64)> = vec![];
        for (i, d) in self.descs.iter().enumerate() {
            if self.asleep.contains(&i) || self.make.paths.gone(d.file) {
                continue;
            }
            let all = self.make.print(d, &mut hashes)?;
            if self.raw[i].0 != all {
                todo.push((i, all));
            }
        }
        let (make, descs) = (&self.make, &self.descs);
        let weight = |i: usize| make.paths.weight(&descs[i], &hashes);
        // Der Treiber braucht für die größten viel länger als für alle anderen. Kämen sie zuletzt oder hintereinander auf
        // denselben Thread, warteten die übrigen Kerne auf sie
        let mut todo: Vec<_> = todo.into_iter().map(|(i, h)| (i, h, weight(i))).collect();
        todo.sort_by_key(|t| std::cmp::Reverse(t.2));
        crate::LOAD.begin_shaders(todo.iter().map(|t| t.2).sum(), !todo.is_empty() && make.cache.is_new());
        let one = |&(i, h, w): &(usize, u64, u64)| (i, h, crate::LOAD.shader(w, || make.build(&descs[i], &hashes)));
        // Eigene Threads: Der Treiber hält jeden lange fest, und beim Start warten Welt und Modelle auf die gemeinsamen
        let own = rayon::ThreadPoolBuilder::new().num_threads(rayon::current_num_threads().min(todo.len().max(1)));
        let next = AtomicUsize::new(0);
        let hand = |_: rayon::BroadcastContext| {
            let mine = std::iter::from_fn(|| todo.get(next.fetch_add(1, Ordering::Relaxed)));
            mine.map(one).collect::<Vec<_>>()
        };
        let mut done = own.build()?.broadcast(hand).into_iter().flatten().collect::<Vec<_>>();
        done.sort_by_key(|d| d.0);
        let mut errs = BTreeSet::new();
        let mut names = vec![];
        for (i, h, r) in done {
            match r {
                Ok(built) => {
                    self.put(i, h, built);
                    names.push(self.descs[i].name);
                }
                Err(e) => {
                    errs.insert(format!("{e:#}"));
                }
            }
        }
        if !names.is_empty() {
            crate::mark("building pipelines", names.join(", "), begin, 0);
            self.make.cache.keep(&self.make.paths);
        }
        if errs.is_empty() { Ok(names) } else { Err(anyhow!(errs.into_iter().collect::<Vec<_>>().join("\n"))) }
    }
    /// Eine fertige einsetzen, an die Stelle der alten
    fn put(&mut self, i: usize, print: u64, built: Built) {
        let p = match built {
            Built::Plain(p) => p,
            Built::Skipped => vk::Pipeline::null(),
            Built::Rays(r) => {
                let raw = r.raw;
                if let Some(old) = self.rays.insert(i, r) {
                    self.make.gpu.destroy_buffer(old.table);
                }
                raw
            }
        };
        let old = std::mem::replace(&mut self.raw[i], (print, p)).1;
        if old != vk::Pipeline::null() {
            self.make.gpu.destroy_pipeline(old);
        }
        self.make.gpu.name_pipe(p, self.descs[i].name);
    }
}
