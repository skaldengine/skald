//! Welche Kacheln gerade im Bild sind. Fehlende kommen neben dem Spiel, bis dahin bleibt die gröbere stehen.
use super::{
    hands::{Done, Hands},
    look::LandLook,
    plants::{Plants, Shown},
    rock::Rocks,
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
    tile::{Key, Known, Pick, Tree},
};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

/// So lange braucht eine neue Kachel von der groben zu ihrer eigenen Gestalt
const GROW: f32 = 0.45;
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
    /// 1 = noch ganz in der Gestalt der gröberen
    young: f32,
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
    draw: Vec<Pick>,
    want: Vec<Key>,
    /// Leere Liste vom letzten Bild. Einige Megabyte jedes Mal neu zu holen, kostet mehr, als sie zu füllen
    spare: Vec<Instance>,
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
            draw: vec![],
            want: vec![],
            spare: vec![],
            n: 0,
        })
    }
    /// Sparsam, solange ein Fenster läuft
    pub fn calm(&self, on: bool) {
        self.hands.calm(on);
    }
    /// Kacheln und Stücke mit Pflanzen, die für diesen Blick noch fehlen
    pub fn missing(&self) -> usize {
        self.want.len() + self.plants.as_ref().map_or(0, Plants::missing)
    }
    /// Kacheln auf der Karte, davon im Bild, Pflanzen im Umkreis, und Bytes ohne die Netze für Strahlen
    pub fn count(&self) -> (usize, usize, usize, u64) {
        let plants = self.plants.as_ref().map_or(0, Plants::count);
        (self.have.len(), self.draw.len(), plants, self.slots.bytes())
    }

    /// Bis alles für diesen Blick da ist, höchstens so lange. Rückgabe: ob nichts mehr fehlt
    pub fn arrive(&mut self, res: &mut Resources, eye: Vec3, limit: Duration) -> Result<bool> {
        let t = Instant::now();
        let grown = self.plants.as_mut().is_none_or(|p| p.arrive(eye, limit));
        loop {
            self.select(eye);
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
    /// Einmal je Bild: Fertiges einhängen, Neues bestellen, Altes abgeben und alle sichtbaren Kacheln ins Bild stellen
    pub fn frame(&mut self, res: &mut Resources, v: &mut View, s: &Shown) -> Result<()> {
        self.n += 1;
        self.slots.tidy(self.n);
        while let Some(d) = self.hands.take(Duration::ZERO) {
            self.put(res, d?);
        }
        let eye = v.cam.pos;
        self.select(eye);
        if self.n.is_multiple_of(LOOK) {
            self.hands.wish(&self.want);
        }
        let n = self.n;
        // Erschien an ihrer Stelle bisher die gröbere, beginnt sie in deren Gestalt
        let fresh = |t: &Tile| t.seen + 1 < n;
        let grown: Vec<bool> = self
            .draw
            .iter()
            .map(|p| !v.cut && fresh(&self.have[&p.key]) && self.have.get(&p.key.parent()).is_some_and(|q| !fresh(q)))
            .collect();
        let mut out = Vec::with_capacity(self.draw.len());
        for (p, born) in self.draw.iter().zip(grown) {
            let Some(t) = self.have.get_mut(&p.key) else { continue };
            t.young = if v.cut {
                0.0
            } else if born {
                1.0
            } else {
                (t.young - v.dt / GROW).max(0.0)
            };
            t.seen = n;
            let lo = p.key.lo(self.tree.cell);
            let mut i = Instance::new(t.mesh, Mat4::from_translation(Vec3::new(lo.x, 0.0, lo.y)));
            i.flags = I_TERRAIN | I_LAND;
            i.tint = [p.morph[0], p.morph[1], t.young * t.young * (3.0 - 2.0 * t.young), 0.0];
            out.push(i);
        }
        self.rocks.show(eye, &mut out);
        let own = std::mem::replace(&mut v.instances, std::mem::take(&mut self.spare));
        v.instances.extend(out.into_iter().chain(own));
        if let Some(p) = &mut self.plants {
            p.frame(&v.cam, s, &res.mesh_ids, &mut v.instances);
        }
        v.land = Some(self.look.clone());
        if self.n.is_multiple_of(16) {
            self.tidy(res, eye);
        }
        Ok(())
    }
    /// Die Liste eines fertigen Bildes für das nächste aufheben
    pub fn keep(&mut self, mut list: Vec<Instance>) {
        list.clear();
        self.spare = list;
    }
    fn select(&mut self, eye: Vec3) {
        self.tree.select(eye, &self.known, &mut self.draw, &mut self.want);
    }
    fn put(&mut self, res: &mut Resources, all: Vec<Done>) {
        for d in all {
            let mesh = res.put_bare(d.mesh);
            self.known.insert(d.key, d.y);
            let t = Tile { mesh, slot: d.slot, y: d.y, seen: 0, young: 0.0 };
            if let Some(old) = self.have.insert(d.key, t) {
                res.drop_bare(old.mesh);
                self.slots.give(old.slot, self.n);
            }
        }
    }
    fn tidy(&mut self, res: &mut Resources, eye: Vec3) {
        let (n, tree) = (self.n, &self.tree);
        let old = |k: &Key, t: &Tile| t.seen + KEEP < n && !tree.keep(*k, eye, t.y);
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
