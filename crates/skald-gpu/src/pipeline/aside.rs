use super::{Pipe, Pipelines, build::Built, crew::humble};
use anyhow::Result;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    thread::JoinHandle,
};

const AT_ONCE: usize = 2;

type Job = JoinHandle<Result<(u64, Built)>>;

#[derive(Default)]
pub(super) struct Aside {
    jobs: HashMap<usize, Job>,
    next: Vec<usize>,
    lacking: HashSet<usize>,
}
impl Aside {
    pub fn has(&self, i: usize) -> bool {
        self.jobs.contains_key(&i)
    }
    fn turn(&mut self) -> Option<usize> {
        let at = match self.jobs.len() {
            n if n < AT_ONCE => 0,
            AT_ONCE => self.next.iter().position(|i| self.lacking.contains(i))?,
            _ => return None,
        };
        let i = (at < self.next.len()).then(|| self.next.remove(at))?;
        self.lacking.remove(&i);
        Some(i)
    }
}

impl Pipelines {
    pub fn made(&self, p: Pipe) -> bool {
        self.raw[p.0].1 != ash::vk::Pipeline::null()
    }
    pub fn beside(&mut self, all: impl Iterator<Item = Pipe>) {
        for p in all {
            if self.asleep.contains(&p.0) && !self.aside.has(p.0) && !self.aside.next.contains(&p.0) {
                self.aside.next.push(p.0);
            }
        }
    }
    pub fn first_beside(&mut self, all: impl Iterator<Item = Pipe>) {
        let new: Vec<_> = all.map(|p| p.0).filter(|i| self.asleep.contains(i) && !self.aside.has(*i)).collect();
        self.aside.next.retain(|i| !new.contains(i));
        self.aside.next.splice(0..0, new);
    }
    pub fn lacking_beside(&mut self, all: impl Iterator<Item = Pipe>) {
        let all: Vec<_> = all.collect();
        self.aside.lacking.extend(all.iter().map(|p| p.0).filter(|i| self.asleep.contains(i)));
        self.first_beside(all.into_iter());
    }
    pub fn doze(&mut self, all: impl Iterator<Item = Pipe>) {
        self.asleep.extend(all.map(|p| p.0));
    }
    pub fn rest(&mut self, all: impl Iterator<Item = Pipe>) {
        for p in all {
            self.aside.next.retain(|i| *i != p.0);
            self.aside.lacking.remove(&p.0);
            self.asleep.insert(p.0);
            let old = std::mem::replace(&mut self.raw[p.0], (0, ash::vk::Pipeline::null())).1;
            if old != ash::vk::Pipeline::null() {
                self.make.gpu.destroy_pipeline(old);
            }
        }
    }
    pub fn is_asleep(&self, p: Pipe) -> bool {
        self.asleep.contains(&p.0)
    }
    pub fn is_begun(&self, p: Pipe) -> bool {
        self.aside.has(p.0)
    }
    pub fn is_in_line(&self, p: Pipe) -> bool {
        self.asleep.contains(&p.0) && self.aside.next.contains(&p.0)
    }
    pub fn beside_left(&self) -> usize {
        self.aside.jobs.len() + self.aside.next.iter().filter(|i| self.asleep.contains(i)).count()
    }
    pub fn has_beside(&self) -> bool {
        !self.aside.jobs.is_empty() || !self.aside.next.is_empty()
    }
    pub fn tend(&mut self) {
        self.take_finished();
        self.begin_next();
    }
    pub fn take_finished(&mut self) {
        let ready: Vec<_> = self.aside.jobs.iter().filter(|j| j.1.is_finished()).map(|j| *j.0).collect();
        for i in ready {
            if let Err(e) = self.fetch(i) {
                log::warn!("{e:#}");
            }
        }
    }
    pub fn begin_next(&mut self) {
        while let Some(i) = self.aside.turn() {
            if !self.asleep.contains(&i) {
                continue;
            }
            let (make, d) = (self.make.clone(), self.descs[i].clone());
            let work = move || {
                humble();
                let mut files = HashMap::new();
                let print = make.print(&d, &mut files)?;
                let built = make.find(&d, &files)?;
                make.cache.keep();
                if Arc::strong_count(&make.cache) == 1 {
                    make.free(built);
                    return Ok((0, Built::Skipped));
                }
                Ok((print, built))
            };
            match std::thread::Builder::new().name("shader".into()).stack_size(8 << 20).spawn(work) {
                Ok(j) => drop(self.aside.jobs.insert(i, j)),
                Err(e) => return log::warn!("a shader cannot be prepared beside the game: {e}"),
            }
        }
    }
    pub(super) fn fetch(&mut self, i: usize) -> Result<()> {
        let Some(j) = self.aside.jobs.remove(&i) else { return Ok(()) };
        let r = j.join().unwrap_or_else(|_| anyhow::bail!("translating a shader crashed"));
        if r.is_err() {
            self.asleep.remove(&i);
        }
        let (print, built) = r?;
        let now = || self.make.print(&self.descs[i], &mut HashMap::new()).ok();
        if !skald_files::finished() && now() != Some(print) {
            self.make.free(built);
            return Ok(());
        }
        self.asleep.remove(&i);
        self.put(i, print, built);
        Ok(())
    }
}
