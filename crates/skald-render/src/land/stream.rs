//! Welche Kacheln gerade im Bild sind. Fehlende kommen neben dem Spiel, bis dahin bleibt die gröbere stehen.
use super::{
    hands::{Done, Hands},
    look::LandLook,
    plants::{Plants, Shown},
    rock::Rocks,
    sight::{Sight, wishes},
    slots::Slots,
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
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

/// So viele Bilder bleibt eine Kachel, die niemand zeichnet
const KEEP: u64 = 240;
/// So viele Bilder nach dem letzten Blick darauf darf wieder gesucht werden, was fehlt
const LOOK: u64 = 4;

struct Tile {
    mesh: u32,
    slot: usize,
    y: [f32; 2],
    /// Bild, in dem sie zuletzt zu sehen war
    seen: u64,
}
pub struct LandStream {
    pub land: Arc<Land>,
    pub look: Arc<LandLook>,
    tree: Tree,
    hands: Hands,
    slots: Arc<Slots>,
    rocks: Rocks,
    plants: Option<Plants>,
    have: HashMap<Key, Tile>,
    known: Known,
    /// Je Kamera
    sights: Vec<Sight>,
    want: Vec<Key>,
    n: u64,
}
impl LandStream {
    /// `quality`: 1 = vier Kacheln der feinsten Stufe in jede Richtung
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
            known: Known::new(),
            sights: vec![],
            want: vec![],
            n: 0,
        })
    }
    /// Sparsam, solange ein Fenster läuft
    pub fn calm(&self, on: bool) {
        self.hands.calm(on);
    }
    /// Kacheln und Stücke mit Pflanzen, die für diese Blicke noch fehlen
    pub fn missing(&self) -> usize {
        self.want.len() + self.plants.as_ref().map_or(0, Plants::missing)
    }
    /// Kacheln auf der Karte, davon im Bild, Pflanzen im Umkreis, und Bytes ohne die Netze für Strahlen
    pub fn count(&self) -> (usize, usize, usize, u64) {
        let plants = self.plants.as_ref().map_or(0, Plants::count);
        let drawn = self.sights.iter().map(|s| s.draw.len()).sum();
        (self.have.len(), drawn, plants, self.slots.bytes())
    }

    /// Bis alles für diese Blicke da ist, höchstens so lange. Rückgabe: ob nichts mehr fehlt
    pub fn arrive(&mut self, res: &mut Resources, eyes: &[Vec3], limit: Duration) -> Result<bool> {
        let t = Instant::now();
        let grown = self.plants.as_mut().is_none_or(|p| p.arrive(eyes, limit));
        loop {
            self.select(eyes);
            if self.want.is_empty() {
                return Ok(grown);
            }
            self.hands.wish(&self.want);
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return Ok(false) };
            if let Some(d) = self.hands.take(rest.min(Duration::from_millis(200))) {
                self.put(res, d?);
            }
        }
    }
    /// Einmal je Bild: Fertiges einhängen, Neues bestellen, Altes abgeben und jeder Kamera hinstellen, was sie sieht
    pub fn frame(&mut self, res: &mut Resources, views: &mut [View], s: &Shown) -> Result<()> {
        self.n += 1;
        self.slots.tidy(self.n);
        // Danach kommt und geht keine Kachel mehr, bis alle Kameras ihre Liste haben
        while let Some(d) = self.hands.take(Duration::ZERO) {
            self.put(res, d?);
        }
        let eyes: Vec<Vec3> = views.iter().map(|v| v.cam.pos).collect();
        self.select(&eyes);
        if self.n.is_multiple_of(LOOK) {
            self.hands.wish(&self.want);
        }
        if let Some(p) = &mut self.plants {
            // Alle Kameras sehen dieselbe Stadt
            p.begin(&eyes, s, &res.mesh_ids, views.first().and_then(|v| v.plan.as_ref()));
        }
        for (k, v) in views.iter_mut().enumerate() {
            let sight = &mut self.sights[k];
            sight.ages.turn();
            for p in &sight.draw {
                let Some(t) = self.have.get_mut(&p.key) else { continue };
                t.seen = self.n;
                let young = sight.ages.young(p.key, (!v.cut).then_some(v.dt));
                let lo = p.key.lo(self.tree.cell);
                let mut i = Instance::new(t.mesh, Mat4::from_translation(Vec3::new(lo.x, 0.0, lo.y)));
                i.flags = I_TERRAIN | I_LAND;
                i.tint = [p.morph[0], p.morph[1], young, 0.0];
                v.instances.push(i);
            }
            self.rocks.show(v.cam.pos, &mut v.instances);
            if let Some(p) = &mut self.plants {
                p.show(k, (&v.cam, v.plan.as_ref()), s, &mut v.instances);
            }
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
    fn put(&mut self, res: &mut Resources, all: Vec<Done>) {
        for d in all {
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
        let near = |k: &Key, t: &Tile| eyes.iter().any(|e| tree.keep(*k, *e, t.y));
        let old = |k: &Key, t: &Tile| t.seen + KEEP < n && !near(k, t);
        let gone: Vec<Key> = self.have.iter().filter(|(k, t)| old(k, t)).map(|(k, _)| *k).collect();
        for k in gone {
            // Fehlt eines von vier Geschwistern, wird keines mehr gezeichnet: das ist hier schon seit Langem so
            let t = self.have.remove(&k).unwrap();
            self.known.remove(&k);
            res.drop_bare(t.mesh);
            self.slots.give(t.slot, n);
        }
    }
    /// Alles von der Karte nehmen
    pub fn free(mut self, res: &mut Resources) {
        self.have.drain().for_each(|(_, t)| res.drop_bare(t.mesh));
        self.rocks.free(res);
    }
}
