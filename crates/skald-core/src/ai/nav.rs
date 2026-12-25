//! Das Netz einer Szene: je Größe eins, dazu Türen, eigene Flächen und Sprünge.
use super::{
    air::Sky,
    bake::{Quarry, Store},
    cover::Covers,
    door::Door,
    far::chart,
    keep::Shelf,
    roam::Roam,
    tend::Job,
};
use crate::{
    assets::{Assets, Height},
    scene::{AgentDesc, NavDesc, ZoneDesc},
    world::{CHAR, CLIMB, Grove, World, is_plant},
};
use anyhow::{Context, Result};
use glam::Vec3;
use rayon::prelude::*;
use skald_nav::{Far, Filter, Jump, JumpKind, Mark, Mesh, OWN, Raster, Scratch, Spot};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

/// Netz für eine Größe
pub struct Net {
    pub desc: AgentDesc,
    pub mesh: Mesh,
    /// Wandert das Netz durch eine Landschaft: ihr grober Plan
    pub(super) far: Option<Arc<Far>>,
}
pub struct Nav {
    pub desc: NavDesc,
    pub nets: Vec<Net>,
    pub doors: Vec<Door>,
    /// Abgeschlossene Türen, in derselben Reihenfolge
    pub shut: Vec<bool>,
    /// Eingeschlagene und entfernte Türen, ebenso
    pub(super) gone: Vec<bool>,
    /// Kosten je Meter der Flächen aus `[[nav.zone]]`
    pub costs: Vec<f32>,
    pub(super) marks: Arc<Vec<Mark>>,
    pub(super) store: Arc<Store>,
    /// Inhalt jeder Kachel, wie er gerade im Netz steht
    pub(super) keys: BTreeMap<(usize, (i32, i32)), u128>,
    /// Kacheln, die neu müssen, und die Bilder, seit denen dort Ruhe ist
    pub(super) dirty: BTreeMap<(i32, i32), u32>,
    pub(super) job: Option<Job>,
    /// Abbild der Kacheln, wie sie gerade sind, sobald jemand eins wollte
    pub(super) shelf: OnceLock<Arc<Shelf>>,
    /// Das Netz wandert mit. `None`: Es liegt auf einer festen Fläche
    pub(super) roam: Option<Roam>,
    pub(super) land: Option<Arc<Height>>,
    pub(super) wet: Arc<skald_render::WaterSet>,
    /// Die davon, die zu einer Landschaft gehören
    pub(super) lakes: Vec<skald_render::WaterDesc>,
    pub(super) grove: Option<Arc<Grove>>,
    pub scratch: Scratch,
    pub sky: Option<Sky>,
    /// Deckung an den Rändern des ersten Netzes, sobald jemand danach fragt
    pub(super) covers: Covers,
    /// Zeit des ersten Baus in Millisekunden und wie viele Kacheln aus dem Speicher kamen
    pub built: (f32, usize),
}

impl World {
    /// Netz der Szene bauen oder aus dem Speicher holen
    pub(crate) fn plan_nav(&mut self, a: &Assets) -> Result<()> {
        let Some(d) = self.scene.nav.clone() else { return Ok(()) };
        self.phys.listen();
        let start = skald_work::Instant::now();
        let mut nav = Nav::new(d, self);
        nav.link_doors(self);
        let file = a.cook.nav_files(&self.scene_name);
        // Ein anderer Prozessor rundet manche Höhe anders und baut diese Kacheln selbst, die übrigen bringt das fertige
        // Spiel mit. Jede heißt nach ihrem Inhalt, also passt zusammen, was in beiden steht
        nav.store = Arc::new(file.iter().filter_map(|f| read(f)).flatten().collect());
        let fresh = nav.build_all(self);
        nav.built = (start.elapsed().as_secs_f32() * 1000.0, nav.keys.len() - fresh);
        let old = || nav.store.len() != nav.keys.values().collect::<BTreeSet<_>>().len();
        if fresh > 0 || !crate::files::finished() && old() {
            // Schreibgeschützt oder schon belegt: Dann baut sie eben der nächste Start noch einmal
            if let Err(e) = nav.write(&file[0]) {
                let f = file[0].display();
                log::warn!("the navigation mesh could not be stored in {f}, so every start builds it again: {e:#}");
            }
        }
        nav.sky = nav.desc.air.map(|d| Sky::new(d, self, nav.grove.as_deref().cloned()));
        nav.store = Default::default();
        self.phys.take_touched();
        self.ai.nav = Some(Box::new(nav));
        Ok(())
    }
}
fn read(f: &std::path::Path) -> Option<Store> {
    let b = crate::files::read(f).ok()?;
    skald_nav::read_tiles(&zstd::decode_all(&b[..]).ok()?).ok()
}
impl Nav {
    fn new(d: NavDesc, w: &World) -> Self {
        let raster = Raster { cell: d.cell, cells: (16.0 / d.cell).round() as usize };
        let roam = Roam::new(d.around);
        let area = roam.is_none().then(|| extent(&d, w, &raster));
        let mesh = || area.map_or_else(|| Mesh::loose(raster), |(corner, size)| Mesh::new(raster, corner, size));
        let agents = if d.agent.is_empty() { vec![AgentDesc::default()] } else { d.agent.clone() };
        let nets = agents.into_iter().map(|desc| Net { desc, mesh: mesh(), far: None }).collect();
        let marks = d.zone.iter().enumerate().map(|(i, p)| {
            let (low, high) = p.heights();
            Mark { area: OWN + i as u8, ring: p.ring(), low, high }
        });
        let mut n = Self {
            nets,
            doors: vec![],
            shut: vec![],
            gone: vec![],
            costs: d.zone.iter().map(|p| p.cost).collect(),
            marks: Arc::new(marks.collect()),
            store: Default::default(),
            keys: BTreeMap::new(),
            dirty: BTreeMap::new(),
            job: None,
            shelf: OnceLock::new(),
            roam,
            land: w.height.clone(),
            wet: w.water.clone(),
            lakes: w.scape.as_ref().map_or(vec![], |s| s.waters().to_vec()),
            grove: Grove::new(w).map(Arc::new),
            scratch: Scratch::default(),
            sky: None,
            covers: Default::default(),
            built: (0.0, 0),
            desc: d,
        };
        let jumps = n.links(w);
        n.nets.iter_mut().for_each(|k| k.mesh.give(jumps.clone()));
        n.chart();
        n.travel(w, true);
        n
    }
    /// Wandert das Netz durch eine Landschaft, braucht jede Größe einen Plan von ihr. Gleiche teilen ihn sich
    fn chart(&mut self) {
        let Some(g) = self.grove.as_ref().filter(|_| self.roam.is_some()) else { return };
        for k in 0..self.nets.len() {
            let d = &self.nets[k].desc;
            let like = |o: &&Net| (o.desc.slope, o.desc.wade) == (d.slope, d.wade);
            let same = self.nets[..k].iter().find(like).and_then(|o| o.far.clone());
            self.nets[k].far = same.or_else(|| Some(Arc::new(chart(&g.country.land, d))));
        }
    }
    /// Sprünge der Szene und alle Leitern, die in ihr stehen
    fn links(&self, w: &World) -> Vec<Jump> {
        let one = |h: &crate::scene::HopDesc| {
            let kind = if h.kind == "ladder" { JumpKind::Ladder } else { JumpKind::Given };
            let j = Jump { kind, from: h.from, to: h.to, poly: 0 };
            std::iter::once(j).chain(h.both.then_some(Jump { from: h.to, to: h.from, ..j }))
        };
        let rungs = w.entities.of(CLIMB).filter_map(|e| Some((e, e.ladder.as_ref()?))).flat_map(|(e, l)| {
            let (up, front) = (e.rot * Vec3::Y * l.height * e.scale.y, e.rot * Vec3::NEG_Z);
            let (from, to) = (e.pos + front * 0.5, e.pos + up - front * 0.6);
            [(from, to), (to, from)].map(|(from, to)| Jump { kind: JumpKind::Ladder, from, to, poly: 0 })
        });
        self.desc.link.iter().flat_map(one).chain(rungs).collect()
    }
    /// Feste Dinge, die im Netz zählen. Türen nicht, durch sie führt der Weg.
    fn counts(&self, w: &World, id: u32) -> bool {
        let Some(e) = w.get(id) else { return true };
        let skip = |n: &String| *n == e.name || *n == e.model || e.tags.contains(n);
        e.char.is_none() && !self.doors.iter().any(|d| d.id == id) && !self.desc.ignore.iter().any(skip)
    }
    pub(super) fn quarry(&self, w: &World) -> Quarry {
        let mut rocks = w.phys.rocks();
        rocks.retain(|r| !is_plant(r.id) && self.counts(w, r.id));
        Quarry {
            rocks,
            height: w.height.clone(),
            water: w.water.clone(),
            grove: self.grove.as_ref().map(|g| g.now(w)),
            marks: self.marks.clone(),
            bodies: Arc::new(self.nets.iter().map(|n| n.desc.body()).collect()),
            raster: self.nets[0].mesh.raster,
            store: self.store.clone(),
        }
    }
    /// Alle Kacheln auf allen Kernen. Rückgabe: So viele waren neu.
    fn build_all(&mut self, w: &World) -> usize {
        let q = self.quarry(w);
        let tiles = self.roam.as_ref().map_or_else(|| self.nets[0].mesh.tiles(), |r| r.list.clone());
        let all: Vec<_> = (0..self.nets.len()).flat_map(|n| tiles.iter().map(move |t| (n, *t, 0))).collect();
        let made: Vec<_> = all.par_iter().map(|w| q.make(*w)).collect();
        let fresh = made.iter().filter(|m| !self.store.contains_key(&m.1)).count();
        self.install(made);
        self.dirty.clear();
        fresh
    }
    pub(super) fn install(&mut self, made: Vec<super::bake::Made>) {
        self.shelf.take();
        let mut by: Vec<Vec<_>> = self.nets.iter().map(|_| vec![]).collect();
        for (n, key, tile) in made {
            // Inzwischen kann jeder dort weggegangen sein
            let Some(t) = tile.filter(|t| self.roam.as_ref().is_none_or(|r| r.has(&t.at))) else { continue };
            self.keys.insert((n, t.at), key);
            by[n].push(t);
        }
        for (n, list) in by.into_iter().enumerate().filter(|l| !l.1.is_empty()) {
            if n == 0 {
                self.covers.stale(&list);
            }
            self.nets[n].mesh.set(list);
        }
    }
    fn write(&self, f: &std::path::Path) -> Result<()> {
        let tile = |((n, at), key): (&(usize, (i32, i32)), &u128)| {
            let m = &self.nets[*n].mesh;
            Some((*key, &**m.tile(m.slot(*at)?)?))
        };
        let b = skald_nav::write_tiles(self.keys.iter().filter_map(tile));
        std::fs::create_dir_all(f.parent().context("no folder")?)?;
        let tmp = crate::files::beside(f);
        std::fs::write(&tmp, zstd::encode_all(&b[..], 3)?)?;
        Ok(std::fs::rename(tmp, f)?)
    }
    /// Kleinstes Netz, auf dem jemand mit diesem Radius Platz hat
    pub fn fit(&self, radius: f32) -> usize {
        let wide = |n: &usize| self.nets[*n].desc.radius + 0.08 >= radius;
        let all = 0..self.nets.len();
        let size = |n: &usize| self.nets[*n].desc.radius;
        let by = |a: &usize, b: &usize| size(a).total_cmp(&size(b));
        all.clone().filter(wide).min_by(by).or(all.max_by(by)).unwrap_or(0)
    }
    pub fn net(&self, name: &str) -> Option<usize> {
        self.nets.iter().position(|n| n.desc.name == name)
    }
    /// Kosten aus der Szene. `costs`: andere für diese Figur, nach Namen
    pub fn filter<'a>(&'a self, costs: &BTreeMap<String, f32>) -> Filter<'a> {
        let mut f = Filter { shut: &self.shut, gone: &self.gone, ..Default::default() };
        self.costs.iter().enumerate().for_each(|(i, c)| f.cost[OWN as usize + i] = *c);
        for (n, c) in costs {
            match &n[..] {
                "water" => f.cost[skald_nav::WATER as usize] = *c,
                "deep" => f.cost[skald_nav::DEEP as usize] = *c,
                "ground" => f.cost[skald_nav::GROUND as usize] = *c,
                "door" => f.door = *c,
                "jump" => f.jump = [*c; 5],
                n => {
                    if let Some(i) = self.desc.zone.iter().position(|z| z.name == n) {
                        f.cost[OWN as usize + i] = *c;
                    }
                    // Der Name einer Tür: Er hat den Schlüssel
                    if let Some(k) = self.door(n) {
                        f.key(k);
                    }
                }
            }
        }
        f
    }
    /// Stelle auf dem Netz bei `p`, großzügig gesucht
    pub fn spot(&self, net: usize, p: Vec3) -> Option<Spot> {
        let m = &self.nets[net].mesh;
        m.nearest(p, 0.8, 1.2).or_else(|| m.nearest(p, 3.0, 3.0))
    }
    pub fn bytes(&self) -> usize {
        let far = |n: &Net| n.far.as_ref().map_or(0, |f| f.bytes());
        self.nets.iter().map(|n| n.mesh.bytes() + far(n)).sum::<usize>()
            + self.sky.as_ref().map_or(0, |s| s.air.bytes())
    }
}
/// Welche Kacheln es überhaupt gibt: das Rechteck der Szene oder alles Feste samt Zonen
fn extent(d: &NavDesc, w: &World, r: &Raster) -> ((i32, i32), (i32, i32)) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    if let [a, b, c, e] = d.area[..] {
        (lo, hi) = (Vec3::new(a.min(c), 0.0, b.min(e)), Vec3::new(a.max(c), 0.0, b.max(e)));
    } else {
        let mut take = |a: Vec3, b: Vec3| (lo, hi) = (lo.min(a), hi.max(b));
        // Straßen eines Landes führen bis an seinen Rand, dorthin soll das Netz nicht von selbst reichen
        let road = |id: u32| w.scene.land.is_some() && w.get(id).is_some_and(|e| e.tags.iter().any(|t| t == "land"));
        w.phys
            .rocks()
            .iter()
            .filter(|k| !is_plant(k.id) && !road(k.id))
            .for_each(|k| take(k.low - d.margin, k.high + d.margin));
        for z in &w.scene.zone {
            let ZoneDesc { pos, size, .. } = z;
            let h = Vec3::new(size[0], 0.0, size[1]) * 0.5;
            take(*pos - h, *pos + h);
        }
        w.entities.of(CHAR).for_each(|e| take(e.pos - d.margin, e.pos + d.margin));
    }
    if lo.x > hi.x {
        (lo, hi) = (Vec3::ZERO, Vec3::ONE);
    }
    let (a, b) = ((r.tile(lo.x), r.tile(lo.z)), (r.tile(hi.x - 0.01), r.tile(hi.z - 0.01)));
    // Nummern der Kacheln haben 20 Bit, vorher wird der Bau zu lang
    let most = |n: i32| n.clamp(1, 256);
    (a, (most(b.0 - a.0 + 1), most(b.1 - a.1 + 1)))
}
