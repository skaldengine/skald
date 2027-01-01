use super::{Crew, Pipe, Pipelines, aside::Aside};
use crate::Gpu;
use anyhow::{Result, ensure};
use ash::vk;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

impl Pipelines {
    pub fn fork(&self, crew: &Arc<Crew>) -> Self {
        Self {
            make: self.make.clone(),
            descs: self.descs.clone(),
            raw: self.raw.iter().map(|r| (r.0, vk::Pipeline::null())).collect(),
            asleep: self.asleep.clone(),
            aside: Aside::default(),
            rays: HashMap::new(),
            late: BTreeSet::new(),
            crew: crew.clone(),
            ready: vec![],
        }
    }
    pub(crate) fn gpu(&self) -> &Arc<Gpu> {
        &self.make.gpu
    }
    pub(crate) fn crew(&self) -> &Arc<Crew> {
        &self.crew
    }
    pub fn whole(&mut self) -> Result<()> {
        self.refresh()?;
        ensure!(!self.crew.is_ended(), "nobody waits for these shaders any more");
        Ok(())
    }
    pub fn warm(&mut self, all: impl Iterator<Item = Pipe>) -> Result<usize> {
        let mut new = 0;
        for p in all {
            ensure!(!self.crew.is_ended(), "nobody waits for these shaders any more");
            let (mut files, d) = (HashMap::new(), &self.descs[p.0]);
            let print = self.make.print(d, &mut files)?;
            if self.raw[p.0].0 == print {
                continue;
            }
            let built = self.make.find(d, &files)?;
            self.make.free(built);
            self.make.cache.keep();
            self.raw[p.0].0 = print;
            new += 1;
        }
        Ok(new)
    }
    pub fn absorb(&mut self, mut new: Self) -> Result<()> {
        let old = self.descs.len();
        ensure!(new.descs.starts_with(&self.descs), "other shaders came in between");
        self.descs = std::mem::take(&mut new.descs);
        self.raw.resize(self.descs.len(), (0, vk::Pipeline::null()));
        for (i, r) in std::mem::take(&mut new.raw).into_iter().enumerate() {
            if self.raw[i].1 == vk::Pipeline::null() && r.1 != vk::Pipeline::null() {
                self.raw[i] = r;
                self.asleep.remove(&i);
            }
        }
        self.asleep.extend(new.asleep.drain().filter(|i| *i >= old));
        self.rays.extend(new.rays.drain());
        Ok(())
    }
}
