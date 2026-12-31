use super::{
    cost::Cost,
    dug::Soil,
    hands::{Done, Hands},
    look::LandLook,
    plants::{Plants, Shown},
    rock::Rocks,
    sight::{Sight, wishes},
    slots::Slots,
    snow,
};
use crate::{
    View,
    res::Resources,
    view::{I_LAND, I_TERRAIN, Instance},
};
use anyhow::Result;
use glam::{Mat4, Vec3};
use skald_gpu::Gpu;
use skald_land::{
    Flora, Land, Shell,
    tile::{Key, Known, Tree},
};
use skald_work::Steps;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

const KEEP: [u64; 2] = [240, 8];
const MOST: [usize; 2] = [1536, 512];
const LEAVE: [usize; 2] = [64, 256];
const LOOK: u64 = 4;
const STILL: f32 = 2e-4;

pub(super) struct Tile {
    mesh: u32,
    slot: usize,
    y: [f32; 2],
    seen: u64,
}
pub struct LandStream {
    pub land: Arc<Land>,
    pub look: Arc<LandLook>,
    pub(super) tree: Tree,
    pub(super) hands: Hands,
    slots: Arc<Slots>,
    rocks: Rocks,
    pub(super) plants: Option<Plants>,
    pub(super) have: HashMap<Key, Tile>,
    pub(super) soil: Soil,
    known: Known,
    sights: Vec<Sight>,
    pub(super) want: Vec<Key>,
    soon: Vec<Vec3>,
    last: Instant,
    gentle: bool,
    n: u64,
}
impl LandStream {
    pub fn new(
        gpu: &Arc<Gpu>,
        res: &mut Resources,
        (land, flora, shells): (Arc<Land>, &Arc<Flora>, &[Shell]),
        look: LandLook,
        quality: f32,
    ) -> Result<Self> {
        let tree = Tree::new(land.desc.cell, quality, land.desc.horizon);
        let rocks = Rocks::new(gpu, res, &land, shells)?;
        let plants = Plants::new(&land, flora)?;
        let (hands, slots) = Hands::new(gpu, &land, tree.top)?;
        Ok(Self {
            land,
            look: Arc::new(look),
            tree,
            hands,
            slots,
            rocks,
            plants,
            have: HashMap::new(),
            soil: Soil::default(),
            known: Known::new(),
            sights: vec![],
            want: vec![],
            soon: vec![],
            last: Instant::now(),
            gentle: false,
            n: 0,
        })
    }
    pub fn calm(&mut self, on: bool) {
        self.gentle = on;
        self.hands.calm(on);
        self.plants.iter_mut().for_each(|p| p.late = on);
    }
    pub fn missing(&self) -> usize {
        self.want.len() + self.soil.stale.len() + self.plants.as_ref().map_or(0, Plants::missing)
    }
    pub fn count(&self) -> (usize, usize, usize, u64) {
        let plants = self.plants.as_ref().map_or(0, Plants::count);
        let drawn = self.sights.iter().map(|s| s.draw.len()).sum();
        (self.have.len(), drawn, plants, self.slots.bytes())
    }

    pub fn arrive(&mut self, res: &mut Resources, eyes: &[Vec3], limit: Duration) -> Result<bool> {
        let (t, mut steps) = (Instant::now(), Steps::new());
        let grown = self.plants.as_mut().is_none_or(|p| p.arrive(res, eyes, limit));
        steps.done("plants");
        self.cost();
        let there = self.arrive_ground(res, eyes, limit.saturating_sub(t.elapsed()))?;
        steps.done("ground");
        if steps.is_long() {
            let (tiles, _, plants, _) = self.count();
            log::info!("The land around was made in {steps}: {plants} plants, {tiles} pieces of ground");
            log::info!("What the ground took: {}. {} MB of memory are free", self.cost(), skald_work::free() >> 20);
        }
        Ok(grown && there)
    }
    pub(crate) fn cost(&self) -> Cost {
        self.hands.cost()
    }
    pub(crate) fn arrive_ground(&mut self, res: &mut Resources, eyes: &[Vec3], limit: Duration) -> Result<bool> {
        let (t, mut hurry) = (Instant::now(), None);
        loop {
            self.select(eyes);
            if self.want.is_empty() && self.soil.stale.is_empty() {
                return Ok(true);
            }
            hurry.get_or_insert_with(|| self.hands.hurry());
            self.hands.wish(&self.first());
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return Ok(false) };
            if let Some(d) = self.hands.take(rest.min(Duration::from_millis(200))) {
                self.put(res, d?);
            }
        }
    }
    pub fn frame(&mut self, res: &mut Resources, views: &mut [View], s: &Shown) -> Result<()> {
        self.n += 1;
        self.slots.tidy(self.n);
        if let Some(d) = self.hands.take(Duration::ZERO) {
            self.put(res, d?);
        }
        let real = std::mem::replace(&mut self.last, Instant::now()).elapsed().as_secs_f32().min(0.1);
        let dt = views.iter().map(|v| v.dt).fold(0.0, f32::max);
        let dt = if dt > STILL || !self.gentle { dt } else { real };
        let eyes: Vec<Vec3> = views.iter().map(|v| v.cam.pos).collect();
        self.select(&eyes);
        for (s, v) in self.sights.iter_mut().zip(&*views) {
            s.ahead.step(v.cam.pos, dt, v.cut);
        }
        if self.n.is_multiple_of(LOOK) {
            self.expect();
        }
        if let Some(p) = &mut self.plants {
            p.begin((&eyes[..], &self.soon[..]), dt, s, res, views.first().and_then(|v| v.plan.as_ref()));
        }
        for (k, v) in views.iter_mut().enumerate() {
            let sight = &mut self.sights[k];
            sight.ages.turn();
            let (mut ground, white) = (vec![], snow::in_rays(&v.air.gpu));
            for p in &sight.draw {
                let Some(t) = self.have.get_mut(&p.key) else { continue };
                t.seen = self.n;
                let young = sight.ages.young(p.key, (!v.cut).then_some(dt));
                let lo = p.key.lo(self.tree.cell);
                let mut i = Instance::new(t.mesh, Mat4::from_translation(Vec3::new(lo.x, 0.0, lo.y)));
                (i.flags, i.snow) = (I_TERRAIN | I_LAND, white);
                i.tint = [p.morph[0], p.morph[1], young, 0.0];
                ground.push(i);
            }
            self.rocks.show(v.cam.pos, &mut ground);
            v.lay(ground);
            v.growth = self.plants.as_ref().map(|p| p.show(k, s, v));
            v.land = Some(self.look.clone());
        }
        if self.n.is_multiple_of(16) {
            self.tidy(res, &eyes);
        }
        Ok(())
    }
    fn select(&mut self, eyes: &[Vec3]) {
        self.sights.resize_with(eyes.len(), Sight::default);
        for (s, eye) in self.sights.iter_mut().zip(eyes) {
            s.select(&self.tree, *eye, &self.known);
        }
        wishes(&self.sights, &mut self.want);
    }
    fn expect(&mut self) {
        self.soon.clear();
        if self.gentle {
            self.soon.extend(self.sights.iter().filter_map(|s| s.ahead.point()));
        }
        if self.soon.is_empty() {
            return self.hands.wish(&self.first());
        }
        let mut all = self.first();
        let mut known: HashSet<Key> = all.iter().copied().collect();
        let mut there = Sight::default();
        for p in &self.soon {
            there.select(&self.tree, *p, &self.known);
            all.extend(there.want.iter().filter(|k| known.insert(**k)));
        }
        self.hands.wish(&all);
    }
    fn put(&mut self, res: &mut Resources, all: Vec<Done>) {
        for d in all {
            self.soil.came(&d, self.tree.cell);
            let mesh = res.put_bare(d.mesh);
            self.known.insert(d.key, d.y);
            let t = Tile { mesh, slot: d.slot, y: d.y, seen: 0 };
            if let Some(old) = self.have.insert(d.key, t) {
                res.drop_bare(old.mesh);
                self.slots.give(old.slot, self.n);
            }
        }
    }
    fn tidy(&mut self, res: &mut Resources, eyes: &[Vec3]) {
        let (n, tree) = (self.n, &self.tree);
        let near = |k: &Key, t: &Tile| eyes.iter().chain(&self.soon).any(|e| tree.keep(*k, *e, t.y));
        let full = self.have.len() > MOST[0] + MOST[1] * eyes.len().saturating_sub(1);
        let keep = KEEP[full as usize];
        let old = |k: &Key, t: &Tile| t.seen + keep < n && !near(k, t);
        let gone: Vec<Key> =
            self.have.iter().filter(|(k, t)| old(k, t)).map(|(k, _)| *k).take(LEAVE[full as usize]).collect();
        for k in gone {
            let t = self.have.remove(&k).unwrap();
            self.known.remove(&k);
            self.soil.stale.remove(&k);
            res.drop_bare(t.mesh);
            self.slots.give(t.slot, n);
        }
    }
    pub fn free(mut self, res: &mut Resources) {
        self.have.drain().for_each(|(_, t)| res.drop_bare(t.mesh));
        self.rocks.free(res);
    }
}
