mod aside;
mod asks;
mod build;
mod care;
mod cold;
mod desc;
mod make;
mod needs;
pub(crate) mod order;
mod own;
mod pushed;
mod rays;
mod shader;
mod stand_in;
#[cfg(test)]
mod tests;

pub use care::remember_death;
pub use desc::{Blend, Kind, PipeDesc};
pub use own::{OWN, Own};
pub(crate) use pushed::{MOST, Nothing};
pub use rays::Rays;

use crate::{Gpu, load::expected};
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

const NOTICED: f32 = 0.1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pipe(usize);

#[derive(Clone)]
pub struct ShaderPaths {
    pub own: Arc<Own>,
    pub src: PathBuf,
    pub ready: PathBuf,
    pub spirv: PathBuf,
    pub driver: PathBuf,
    pub slangc: PathBuf,
    pub blank: bool,
}

pub struct Pipelines {
    make: Maker,
    descs: Vec<PipeDesc>,
    raw: Vec<(u64, vk::Pipeline)>,
    asleep: HashSet<usize>,
    aside: Aside,
    rays: HashMap<usize, Rays>,
    late: BTreeSet<&'static str>,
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
        p.make.careful = care::needed(gpu, &p.make.paths.driver);
        p.make.cache = Cache::read(gpu, &p.make.paths, p.make.careful)?.into();
        Ok(p)
    }
    pub fn none(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Self {
        Self {
            make: Maker { gpu: gpu.clone(), paths, cache: Cache::none(gpu).into(), careful: false },
            descs: vec![],
            raw: vec![],
            asleep: HashSet::new(),
            aside: Aside::default(),
            rays: HashMap::new(),
            late: BTreeSet::new(),
        }
    }
    pub fn add(&mut self, d: PipeDesc) -> Pipe {
        let p = self.place(d);
        self.asleep.remove(&p.0);
        p
    }
    fn place(&mut self, d: PipeDesc) -> Pipe {
        if let Some(k) = self.descs.iter().position(|o| *o == d) {
            return Pipe(k);
        }
        self.descs.push(d);
        self.raw.push((0, vk::Pipeline::null()));
        Pipe(self.descs.len() - 1)
    }
    pub fn later(&mut self, d: PipeDesc) -> Pipe {
        let n = self.descs.len();
        let p = self.place(d);
        if p.0 == n {
            self.asleep.insert(n);
        }
        p
    }
    pub fn resting<T>(&mut self, sleeps: impl Fn(&str) -> bool, register: impl FnOnce(&mut Self) -> T) -> T {
        let (first, slept) = (self.descs.len(), self.asleep.clone());
        let out = register(self);
        let new = slept.into_iter().chain(first..self.descs.len());
        self.asleep.extend(new.filter(|i| sleeps(self.descs[*i].file)));
        out
    }
    pub fn soon(&mut self, all: impl Iterator<Item = Pipe>) {
        for p in all {
            self.asleep.remove(&p.0);
        }
    }
    pub fn late(&self) -> impl Iterator<Item = &'static str> {
        self.late.iter().copied()
    }
    pub fn wake(&mut self, who: impl FnOnce() -> String, all: impl Iterator<Item = Pipe>) -> Result<()> {
        let new: Vec<Pipe> = all.filter(|p| self.asleep.contains(&p.0)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let (begin, names) = (Instant::now(), new.iter().map(|p| self.descs[p.0].name).collect::<Vec<_>>());
        self.late.extend(&names);
        let r = self.rouse(new);
        let s = begin.elapsed().as_secs_f32();
        if s > NOTICED {
            log::info!("The picture waited {s:.1} s for {}, which came with {}", names.join(", "), who());
        }
        r
    }
    fn rouse(&mut self, new: Vec<Pipe>) -> Result<()> {
        for p in &new {
            self.fetch(p.0)?;
            self.asleep.remove(&p.0);
        }
        let new: Vec<Pipe> = new.into_iter().filter(|p| !self.made(*p)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let r = self.refresh().map(drop);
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
    pub fn rays(&self, p: Pipe) -> Option<&Rays> {
        self.rays.get(&p.0)
    }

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
        let sizes: Vec<_> = todo.iter().map(|t| make.paths.weight(&descs[t.0], &hashes)).collect();
        let sure = sizes.iter().all(Option::is_some);
        let one = |((i, h), size): ((usize, u64), Option<u64>)| (i, h, expected(descs[i].name, size));
        let mut todo: Vec<_> = todo.into_iter().zip(sizes).map(one).collect();
        todo.sort_by(|a, b| b.2.total_cmp(&a.2));
        let hands = if make.careful { 1 } else { rayon::current_num_threads().min(todo.len().max(1)) };
        let first = !todo.is_empty() && make.cache.is_new();
        crate::LOAD.begin_shaders(todo.iter().map(|t| t.2).collect(), hands, sure, first);
        let one = |&(i, h, e): &(usize, u64, f32)| (i, h, crate::LOAD.shader(e, || make.build(&descs[i], &hashes)));
        let own = rayon::ThreadPoolBuilder::new().num_threads(hands);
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
