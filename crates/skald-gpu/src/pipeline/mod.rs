//! Alle Pipelines der Engine: anmelden, nachschlagen und bei geänderten Shadern ersetzen.
mod build;
mod desc;
mod own;
mod rays;
mod shader;
#[cfg(test)]
mod tests;

pub use desc::{Blend, Kind, PipeDesc};
pub use own::{OWN, Own};
pub use rays::Rays;

use crate::Gpu;
use anyhow::{Result, anyhow};
use ash::vk;
use build::Built;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

/// So oft wird beim Übersetzen aufgehoben, was der Treiber schon fertig hat. Wer das Spiel mitten im ersten Start
/// schließt, fängt dann nicht von vorn an
const SAVE: Duration = Duration::from_secs(4);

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
    gpu: Arc<Gpu>,
    paths: ShaderPaths,
    descs: Vec<PipeDesc>,
    raw: Vec<(u64, vk::Pipeline)>,
    /// Angemeldet, aber noch nicht gebraucht, siehe [`Self::later`]
    asleep: HashSet<usize>,
    /// Shader-Tabellen der Strahlen-Pipelines
    rays: HashMap<usize, Rays>,
    vk_cache: vk::PipelineCache,
    /// So groß war das Gemerkte zuletzt auf der Platte
    stored: AtomicUsize,
}

impl Drop for Pipelines {
    fn drop(&mut self) {
        let all = self.raw.iter().map(|r| r.1).filter(|p| *p != vk::Pipeline::null());
        all.for_each(|p| self.gpu.destroy_pipeline(p));
        unsafe { self.gpu.dev.destroy_pipeline_cache(self.vk_cache, None) };
    }
}

impl Pipelines {
    pub fn new(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Result<Self> {
        let blob = std::fs::read(&paths.driver).unwrap_or_default();
        let mut p = Self::none(gpu, paths);
        let ci = vk::PipelineCacheCreateInfo::default().initial_data(&blob);
        p.vk_cache = unsafe { gpu.dev.create_pipeline_cache(&ci, None)? };
        p.stored = blob.len().into();
        Ok(p)
    }
    /// Platzhalter ohne eine einzige Pipeline
    pub fn none(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Self {
        let vk_cache = vk::PipelineCache::null();
        Self {
            gpu: gpu.clone(),
            paths,
            descs: vec![],
            raw: vec![],
            asleep: HashSet::new(),
            rays: HashMap::new(),
            vk_cache,
            stored: AtomicUsize::new(0),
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
    /// Diese sicher auch, noch vor dem ersten Bild: Das nächste [`Self::refresh`] baut sie mit allen anderen
    pub fn soon(&mut self, all: impl Iterator<Item = Pipe>) {
        for p in all {
            self.asleep.remove(&p.0);
        }
    }
    /// Ab jetzt werden sie gebraucht. Beim ersten Mal baut das, alle nebeneinander, danach kostet es nichts
    pub fn wake(&mut self, all: impl Iterator<Item = Pipe>) -> Result<()> {
        let new: Vec<Pipe> = all.filter(|p| self.asleep.remove(&p.0)).collect();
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
            if self.asleep.contains(&i) || self.paths.gone(d.file) {
                continue;
            }
            let mut all = 0u64;
            for (e, _) in &d.entries {
                let file = self.paths.real(d.file, e);
                if !hashes.contains_key(file) {
                    hashes.insert(file.into(), self.paths.source_hash(file)?);
                }
                all = all.rotate_left(1) ^ hashes[file];
            }
            // Null hieße: noch nie gebaut
            all |= 1;
            if self.raw[i].0 != all {
                todo.push((i, all));
            }
        }
        let this = &*self;
        // Der Treiber braucht für die größten viel länger als für alle anderen. Kämen sie zuletzt oder hintereinander auf
        // denselben Thread, warteten die übrigen Kerne auf sie
        todo.sort_by_cached_key(|(i, _)| std::cmp::Reverse(this.paths.weight(&this.descs[*i], &hashes)));
        crate::LOAD.begin_shaders(todo.len());
        let saved = Mutex::new(begin);
        let one = |&(i, h): &(usize, u64)| {
            let p = this.build(&this.descs[i], &hashes);
            crate::LOAD.shader();
            // Nur einer schreibt, die anderen übersetzen weiter
            if let Ok(mut t) = saved.try_lock()
                && t.elapsed() > SAVE
            {
                this.keep();
                *t = Instant::now();
            }
            (i, h, p)
        };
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
                    let p = match built {
                        Built::Plain(p) => p,
                        Built::Skipped => vk::Pipeline::null(),
                        Built::Rays(r) => {
                            let raw = r.raw;
                            if let Some(old) = self.rays.insert(i, r) {
                                self.gpu.destroy_buffer(old.table);
                            }
                            raw
                        }
                    };
                    if self.raw[i].1 != vk::Pipeline::null() {
                        self.gpu.destroy_pipeline(self.raw[i].1);
                    }
                    self.raw[i] = (h, p);
                    self.gpu.name_pipe(p, self.descs[i].name);
                    names.push(self.descs[i].name);
                }
                Err(e) => {
                    errs.insert(format!("{e:#}"));
                }
            }
        }
        if !names.is_empty() {
            crate::mark("building pipelines", names.join(", "), begin, 0);
            self.keep();
        }
        if errs.is_empty() { Ok(names) } else { Err(anyhow!(errs.into_iter().collect::<Vec<_>>().join("\n"))) }
    }
    /// Was der Treiber übersetzt hat, für den nächsten Start aufheben. Kam nichts dazu, bleibt die Datei: Es sind
    /// Dutzende MB, und Neues macht sie immer größer
    fn keep(&self) {
        let Ok(size) = (unsafe { self.cache_size() }) else { return };
        if size == self.stored.load(Ordering::Relaxed) {
            return;
        }
        let Ok(b) = (unsafe { self.gpu.dev.get_pipeline_cache_data(self.vk_cache) }) else { return };
        self.stored.store(b.len(), Ordering::Relaxed);
        let p = &self.paths.driver;
        p.parent().map(std::fs::create_dir_all);
        // Erst daneben: Eine halbe Datei nach einem Absturz ließe den Treiber alles neu übersetzen
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, b).and_then(|_| std::fs::rename(&tmp, p)).is_err() {
            std::fs::remove_file(&tmp).ok();
        }
    }
    unsafe fn cache_size(&self) -> Result<usize, vk::Result> {
        let (get, mut n) = (self.gpu.dev.fp_v1_0().get_pipeline_cache_data, 0);
        unsafe { get(self.gpu.dev.handle(), self.vk_cache, &mut n, std::ptr::null_mut()) }.result_with_success(n)
    }
}
