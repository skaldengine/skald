mod aside;
mod asks;
mod at_work;
mod build;
mod care;
mod cold;
mod crew;
mod desc;
mod fork;
mod make;
mod needs;
mod note;
mod once;
pub(crate) mod order;
mod own;
mod pushed;
mod rays;
mod ready;
mod refresh;
mod shader;
mod stand_in;
mod stored;
pub(crate) mod tables;
#[cfg(test)]
mod tests;

pub use at_work::{Work, at_work};
pub use crew::{Crew, humble};
pub use desc::{Blend, Kind, PipeDesc};
pub use make::keep_pipelines;
pub use note::{is_making, remember_death};
pub use own::{Chosen, OWN, Own};
pub(crate) use pushed::{MOST, Nothing};
pub use rays::Rays;
pub(crate) use stored::programs;

use crate::Gpu;
use anyhow::Result;
use ash::vk;
use aside::Aside;
use care::Care;
use make::{Cache, Maker};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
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
    crew: Arc<Crew>,
    ready: Vec<ready::Ready>,
}

impl Drop for Pipelines {
    fn drop(&mut self) {
        self.forget();
        let all = self.raw.iter().map(|r| r.1).filter(|p| *p != vk::Pipeline::null());
        all.for_each(|p| self.make.gpu.destroy_pipeline(p));
    }
}

impl Pipelines {
    pub fn new(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Result<Self> {
        let mut p = Self::none(gpu, paths);
        let (driver, care) = (&p.make.paths.driver, Care::of(gpu, &p.make.paths.driver));
        p.make.cache = Cache::read(gpu, care.store(driver))?;
        p.make.care = care.into();
        Ok(p)
    }
    pub fn none(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Self {
        Self {
            make: Maker { gpu: gpu.clone(), paths, cache: Cache::none(gpu).into(), care: Default::default() },
            descs: vec![],
            raw: vec![],
            asleep: HashSet::new(),
            aside: Aside::default(),
            rays: HashMap::new(),
            late: BTreeSet::new(),
            crew: Default::default(),
            ready: vec![],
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
    pub fn died(&self, p: Pipe) -> bool {
        let d = &self.descs[p.0];
        let sum = || self.make.print(d, &mut HashMap::new());
        !self.make.care.is_calm() && sum().is_ok_and(|n| self.make.care.died(&build::program(d, n)))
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
    pub fn knows(&self, file: &str) -> bool {
        self.descs.iter().any(|d| d.file == file)
    }
    pub fn desc(&self, p: Pipe) -> &PipeDesc {
        &self.descs[p.0]
    }
    pub fn get(&self, p: Pipe) -> vk::Pipeline {
        self.raw[p.0].1
    }
    pub fn rays(&self, p: Pipe) -> Option<&Rays> {
        self.rays.get(&p.0)
    }
}
