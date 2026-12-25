use super::{Pipe, Pipelines, build::Built};
use anyhow::Result;
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

const AT_ONCE: usize = 2;

type Job = JoinHandle<Result<(u64, Built)>>;

#[derive(Default)]
pub(super) struct Aside {
    jobs: HashMap<usize, Job>,
    next: Vec<usize>,
}
impl Aside {
    pub fn has(&self, i: usize) -> bool {
        self.jobs.contains_key(&i)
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
    pub fn tend(&mut self) {
        let ready: Vec<_> = self.aside.jobs.iter().filter(|j| j.1.is_finished()).map(|j| *j.0).collect();
        for i in ready {
            if let Err(e) = self.fetch(i) {
                log::warn!("{e:#}");
            }
        }
        while self.aside.jobs.len() < AT_ONCE && !self.aside.next.is_empty() {
            let i = self.aside.next.remove(0);
            if !self.asleep.contains(&i) {
                continue;
            }
            let (make, d) = (self.make.clone(), self.descs[i].clone());
            let work = move || {
                humble();
                let mut files = HashMap::new();
                let print = make.print(&d, &mut files)?;
                let built = make.build(&d, &files)?;
                make.cache.keep(&make.paths);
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
        if !skald_files::finished() && self.make.print(&self.descs[i], &mut HashMap::new())? != print {
            self.make.free(built);
            return Ok(());
        }
        self.asleep.remove(&i);
        self.put(i, print, built);
        Ok(())
    }
}

fn humble() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        unsafe { SetThreadPriority(GetCurrentThread(), -2) };
    }
}
