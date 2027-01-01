#[cfg(test)]
mod tests;

use super::{
    detail::{Detail, Gaze, LEAST, level},
    lacking::Lacking,
    ripen::Ripen,
    supply::{Job, Piece, Supply},
};
use anyhow::Result;
use skald_core::{
    assets::{Assets, Needs, is_outlook},
    world::World,
};
use skald_gpu::{Gpu, LOAD};
use skald_render::{MaterialDesc, Renderer, Shelf};
use skald_work::part;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};

const ROUND: usize = 12;
const FIRST: u32 = 512;
const FREE: f32 = 1024.0;

pub(super) struct Want {
    px: f32,
    pub(super) since: Instant,
}
pub struct Stock {
    supply: Supply,
    ripen: Ripen,
    detail: Detail,
    pub need: Needs,
    pub(super) next: Needs,
    pub(super) want: HashMap<String, Want>,
    pub(super) thrift: f32,
    pub(super) slim: bool,
    pub(super) refused: u64,
    pub(super) clean: Option<[usize; 2]>,
    pub share: f32,
    more: Vec<(String, MaterialDesc)>,
    lacking: Lacking,
    pub short: bool,
}

impl Stock {
    pub fn new(gpu: &Arc<Gpu>, a: &Assets) -> Result<Self> {
        let mats = a.materials()?;
        Ok(Self {
            supply: Supply::new(gpu, &a.cook)?,
            ripen: Ripen::new(&a.cook),
            detail: Detail::new(&mats, &a.shelf_for(&mats)),
            need: Needs::default(),
            next: Needs::default(),
            want: HashMap::new(),
            thrift: 1.0,
            slim: false,
            refused: 0,
            clean: None,
            share: 0.84,
            more: vec![],
            lacking: Lacking::default(),
            short: true,
        })
    }
    pub fn hurry(&self, limit: Duration) {
        if limit < Duration::MAX {
            self.supply.soon();
        }
    }
    pub fn arriving(&self) -> bool {
        !self.supply.idle()
    }
    pub fn set_materials(&mut self, m: &[(String, MaterialDesc)], shelf: &Shelf) {
        self.detail = Detail::new(m, shelf);
        self.detail.learn(&self.more, shelf);
    }
    pub fn learn(&mut self, a: &Assets) -> Vec<(String, MaterialDesc)> {
        let all: BTreeSet<_> = self.need.models.union(&self.next.models).filter(|n| is_outlook(n)).collect();
        let new = a.outlook_materials(all.into_iter().filter(|n| self.more.iter().all(|m| m.0 != **n)));
        self.detail.learn(&new, &Shelf::default());
        self.more.extend(new.iter().cloned());
        new
    }
    pub fn calm(&self, on: bool) {
        self.supply.calm(on);
    }
    pub fn enter(&mut self, need: Needs, next: Needs) {
        (self.need, self.next) = (need, next);
        self.short = true;
        self.clean = None;
    }
    pub fn lacks(&self, r: &Renderer) -> bool {
        !self.meshes(r, &self.need).is_empty() || !self.sets(r, &self.need).is_empty()
    }

    pub fn fill(&mut self, r: &mut Renderer, w: &World, g: &Gaze, limit: Duration) -> Result<bool> {
        let t = Instant::now();
        loop {
            let mut jobs = self.meshes(r, &self.need);
            if jobs.is_empty() {
                self.look(r, w, g, 1);
                jobs = self.sets(r, &self.need);
                let finer = self.finer(r);
                let px = |n: &str| r.res.sets.get(n).map_or(0, |s| s.px);
                jobs.extend(if limit < Duration::MAX { self.ripen.quick(finer, FIRST, px) } else { finer });
            }
            if jobs.is_empty() && self.supply.idle() {
                self.lacking.forbid(&self.need, r.res.edition())?;
                self.short = false;
                return Ok(true);
            }
            self.supply.wish(jobs, r.res.names());
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return Ok(false) };
            self.receive(r, rest.min(Duration::from_millis(200)), 64)?;
        }
    }
    pub fn fill_missing(&mut self, r: &mut Renderer) -> Result<()> {
        let list = |s: &Self, r: &Renderer| [s.sets(r, &s.need), s.meshes(r, &s.need)].concat();
        let mut jobs = list(self, r);
        if jobs.is_empty() {
            return self.lacking.forbid(&self.need, r.res.edition());
        }
        log::info!("The next scene was not ready, {} models and textures are missing", jobs.len());
        self.calm(false);
        while !jobs.is_empty() {
            self.supply.wish(jobs, r.res.names());
            self.receive(r, Duration::from_millis(200), 64)?;
            jobs = list(self, r);
        }
        self.calm(true);
        self.lacking.forbid(&self.need, r.res.edition())
    }
    pub fn share(&self, r: &Renderer) -> f32 {
        let all = self.need.sets.len() + self.need.models.len();
        let open = self.sets(r, &self.need).len() + self.meshes(r, &self.need).len();
        1.0 - open as f32 / all.max(1) as f32
    }
    pub fn load_ahead(&self) {
        let sets = self.need.sets.iter().map(|n| Job::Set(n.clone(), FIRST)).collect();
        self.supply.wish(sets, Default::default());
    }
    pub fn load_first(&mut self, r: &mut Renderer) -> Result<()> {
        let mut jobs = self.meshes(r, &self.need);
        let sets = self.sets(r, &self.need).into_iter();
        jobs.extend(sets.map(|j| if let Job::Set(n, _) = j { Job::Set(n, FIRST) } else { j }));
        LOAD.begin(2, jobs.len());
        self.supply.wish(jobs, r.res.names());
        while !self.supply.idle() {
            self.receive(r, Duration::from_millis(200), 64)?;
        }
        self.lacking.forbid(&self.need, r.res.edition())
    }
    pub fn load_sets(
        &mut self,
        r: &mut Renderer,
        w: &World,
        g: &Gaze,
        limit: Duration,
        busy: &dyn Fn() -> bool,
    ) -> Result<()> {
        self.supply.aside();
        self.look(r, w, g, 1);
        LOAD.begin(3, self.sets(r, &self.need).len() + self.finer(r).len());
        while busy() {
            if self.fill(r, w, g, Duration::from_millis(40))? {
                return Ok(());
            }
        }
        self.fill(r, w, g, limit).map(drop)
    }

    pub fn frame(&mut self, r: &mut Renderer, w: &World, g: &Gaze) -> Result<()> {
        {
            part!("arrivals");
            self.receive(r, Duration::ZERO, 3)?;
            self.lacking.tell(&self.need, r.res.edition());
        }
        let done = {
            part!("look");
            self.look(r, w, g, ROUND)
        };
        if done {
            part!("wishes");
            let mut jobs = self.sets(r, &self.need);
            jobs.extend(self.meshes(r, &self.need));
            self.short = !jobs.is_empty();
            jobs.extend(self.finer(r));
            jobs.extend(self.sets(r, &self.next));
            jobs.extend(self.meshes(r, &self.next));
            jobs.extend(self.coarser(r));
            if jobs.is_empty() && self.supply.idle() {
                self.ripen.go();
            }
            self.supply.wish(jobs, r.res.names());
        }
        part!("tidy");
        self.tidy(r);
        Ok(())
    }
    fn receive(&mut self, r: &mut Renderer, wait: Duration, most: usize) -> Result<()> {
        let mut wait = wait;
        for _ in 0..most {
            let Some(p) = self.supply.take(wait) else { break };
            match p? {
                Piece::Set(n, s) => r.res.put_set(&n, s)?,
                Piece::Mesh(n, m) => drop(r.res.put_mesh(&n, *m)),
                Piece::Lacks(n, edition, why) => self.lacking.note(n, edition, why),
            }
            LOAD.step();
            wait = Duration::ZERO;
        }
        Ok(())
    }

    fn look(&mut self, r: &Renderer, w: &World, g: &Gaze, part: usize) -> bool {
        let Some(seen) = self.detail.look(w, &r.res, g, part) else { return false };
        let now = Instant::now();
        for (n, px) in seen {
            let a = self.want.entry(n).or_insert(Want { px, since: now });
            if level(px) >= level(a.px) {
                a.since = now;
            }
            a.px = px;
        }
        self.refused = r.gpu.refusals();
        let slim = self.slim;
        (self.slim, self.thrift) = self.saving(r);
        if slim != self.slim {
            self.supply.slim(self.slim);
            log::debug!("Roughness, metal and occlusion at {} size", if slim { "full" } else { "half" });
        }
        true
    }
    pub fn wanted(&self, n: &str) -> u32 {
        self.wish(n, 1.0)
    }
    pub fn eased(&self) -> f32 {
        self.thrift
    }
    pub(super) fn goal(&self, n: &str) -> u32 {
        self.wish(n, self.thrift)
    }
    pub(super) fn wish(&self, n: &str, k: f32) -> u32 {
        let rest = if self.detail.knows(n) { LEAST } else { level(FREE * k) };
        self.want.get(n).map_or(rest, |w| level(w.px * k))
    }

    fn meshes(&self, r: &Renderer, n: &Needs) -> Vec<Job> {
        let missing = |m: &&String| !r.res.mesh_ids.contains_key(*m) && !self.lacking.waits(m, r.res.edition());
        n.models.iter().filter(missing).cloned().map(Job::Mesh).collect()
    }
    fn sets(&self, r: &Renderer, n: &Needs) -> Vec<Job> {
        let new = n.sets.iter().filter(|s| !r.res.sets.contains_key(*s));
        new.map(|s| Job::Set(s.clone(), self.goal(s))).collect()
    }
    fn finer(&self, r: &Renderer) -> Vec<Job> {
        let mut v: Vec<_> = self
            .need
            .sets
            .iter()
            .filter_map(|n| Some((n, r.res.sets.get(n)?, self.goal(n))))
            .filter(|(_, s, px)| s.px < *px.min(&s.full) || s.slim && !self.slim)
            .map(|(n, s, px)| (px as f32 / s.px as f32, Job::Set(n.clone(), px.max(s.px))))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|x| x.1).collect()
    }
}
