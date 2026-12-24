//! Bewuchs eines Landes im Bild: Stücke kommen neben dem Spiel, kleine Pflanzen nur nahe der Kamera, große weit weg.
//! Sie liegen auf der Karte, und die sucht heraus, was zu sehen ist, siehe `fields/meadow.rs`.
mod cell;
mod dug;
mod edge;
mod sow;
mod way;

use super::crew::Crew;
use crate::{
    Plan, View,
    fields::{Growth, Soil, Sort},
    res::Resources,
};
use anyhow::Result;
use cell::Cell;
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Dug, Flora, Land};
use skald_work::gather;
use sow::{Sower, Sown};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Kante eines Stücks und bis zu welcher Sichtweite seine Arten reichen. Das erste ist das Gras
const RINGS: [(f32, f32); 5] = [(16.0, 0.0), (32.0, 100.0), (64.0, 320.0), (128.0, 1000.0), (256.0, f32::MAX)];
/// Weiter als so wächst kein Gras: Jedes sichtbare Stück ist eine Zeile in der Tabelle der Dinge
pub(super) const GRASS: f32 = 75.0;
/// Stücke, die fertig sind, nimmt ein Bild nur, bis so viele Pflanzen dazugekommen sind. Der Rest wartet auf das nächste
const PORTION: usize = 6000;
/// So viele Bilder bleibt ein Stück, das zu weit weg ist: das zweite, sobald mehr als [`FULL`] Blöcke belegt sind
const KEEP: [u64; 2] = [240, 16];
const FULL: usize = 1 << 16;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Key {
    ring: u8,
    x: i32,
    z: i32,
}
impl Key {
    fn lo(self) -> Vec2 {
        Vec2::new(self.x as f32, self.z as f32) * RINGS[self.ring as usize].0
    }
    /// Das Stück dieses Rings, in dem die Stelle liegt
    fn at(ring: usize, p: Vec2) -> Self {
        let c = (p / RINGS[ring].0).floor().as_ivec2();
        Self { ring: ring as u8, x: c.x, z: c.y }
    }
    fn number(self) -> u64 {
        let part = |v: i32| (v as u32 & 0x0FFF_FFFF) as u64;
        (self.ring as u64) << 56 | part(self.x) << 28 | part(self.z)
    }
    fn distance(self, p: Vec2) -> f32 {
        let h = RINGS[self.ring as usize].0 * 0.5;
        ((p - self.lo() - h).abs() - h).max(Vec2::ZERO).length()
    }
}
/// Was das Spiel zu diesem Bild sagt
pub struct Shown<'a> {
    /// Anteil der kleinen Pflanzen, 0 bis 1
    pub amount: f32,
    /// Anteil von allem, was zugleich stehen darf: So bleibt es unter der Grenze der Zeit, siehe `frame/portraits`
    pub share: f32,
    /// Gefällte und gepflückte
    pub cut: &'a Arc<HashSet<u64>>,
}
pub struct Plants {
    land: Arc<Land>,
    flora: Arc<Flora>,
    /// Sichtweite je Ring, 0 = nichts zu tun
    reach: [f32; 5],
    crew: Crew<Key, Sown>,
    have: BTreeMap<Key, Cell>,
    /// Was davon auf der Karte liegt
    soil: Arc<Mutex<Soil>>,
    sorts: Arc<Vec<Sort>>,
    /// Bis zu welchem Teil ihrer Sichtweite sie stehen, je Kamera, siehe `cell::limit`
    limit: Vec<[f32; 3]>,
    /// Wohin die Grenzen wandern, und wo jede Kamera stand, als das feststand
    goal: Vec<([f32; 3], Vec3)>,
    /// Anteil des Grases beim letzten Bild, und [`Shown::share`]
    amount: f32,
    share: f32,
    /// Gefällte, und in welchem Stück sie wo standen
    cut: Arc<HashSet<u64>>,
    gaps: HashMap<Key, Vec<Vec3>>,
    /// Straßen und Häuser, auf denen nichts wächst
    plan: Option<Plan>,
    /// Was im Spiel gegraben ist: Dort wächst kein Gras
    dug: Option<Arc<Dug>>,
    want: Vec<Key>,
    /// Was zwischen zwei Bildern fertig wird, wächst heran, statt dazustehen
    pub late: bool,
    n: u64,
}
fn ring(far: f32) -> usize {
    (1..5).find(|k| far <= RINGS[*k].1).unwrap_or(4)
}
impl Plants {
    /// `None`: Hier wächst nichts
    pub fn new(land: &Arc<Land>, flora: &Arc<Flora>) -> Result<Option<Self>> {
        let mut reach = [0f32; 5];
        for g in &flora.grasses {
            reach[0] = reach[0].max(g.desc.far.min(GRASS));
        }
        for k in &flora.kinds {
            let r = &mut reach[ring(k.desc.far)];
            *r = r.max(k.desc.far);
        }
        if reach == [0.0; 5] {
            return Ok(None);
        }
        let sower = Sower::new(land.clone(), flora.clone());
        let sorts = Arc::new(sower.sorts());
        let n = std::thread::available_parallelism().map_or(4, |n| n.get());
        let crew = Crew::new("plants", (n / 4).clamp(2, 4), move |k| sower.sow(k))?;
        Ok(Some(Self {
            land: land.clone(),
            flora: flora.clone(),
            reach,
            crew,
            have: BTreeMap::new(),
            soil: Arc::new(Mutex::new(Soil::new(&sorts))),
            sorts,
            limit: vec![],
            goal: vec![],
            amount: 1.0,
            share: 1.0,
            cut: Arc::default(),
            gaps: HashMap::new(),
            plan: None,
            dug: None,
            want: vec![],
            late: false,
            n: 0,
        }))
    }
    pub fn missing(&self) -> usize {
        self.want.len()
    }
    pub fn count(&self) -> usize {
        self.soil.lock().unwrap().count()
    }
    /// `soon`: wo die Kameras gleich sind. Was nur dort fehlt, kommt zuletzt
    fn select(&mut self, eyes: &[Vec3], soon: &[Vec3]) {
        self.want.clear();
        eyes.iter().chain(soon).for_each(|e| self.look_around(e.xz()));
        let reach = self.reach;
        self.want.sort_by(|a, b| {
            let d = |k: &Key| {
                let near = eyes.iter().map(|e| k.distance(e.xz())).fold(f32::MAX, f32::min);
                near / reach[k.ring as usize]
            };
            d(a).total_cmp(&d(b)).then(a.cmp(b))
        });
        // Was zwei Kameras vermissen, steht jetzt nebeneinander
        self.want.dedup();
    }
    fn look_around(&mut self, eye: Vec2) {
        for (ring, far) in self.reach.iter().enumerate().filter(|r| *r.1 > 0.0) {
            let edge = RINGS[ring].0;
            let (a, b) = (((eye - *far) / edge).floor().as_ivec2(), ((eye + *far) / edge).floor().as_ivec2());
            for z in a.y..=b.y {
                for x in a.x..=b.x {
                    let k = Key { ring: ring as u8, x, z };
                    if k.distance(eye) > *far {
                        continue;
                    }
                    match self.have.get_mut(&k) {
                        Some(c) => c.seen = self.n,
                        None => self.want.push(k),
                    }
                }
            }
        }
    }
    /// Warten, bis alles um diese Stellen da ist
    pub fn arrive(&mut self, res: &Resources, eyes: &[Vec3], limit: Duration) -> bool {
        let t = Instant::now();
        self.measure(res);
        self.select(eyes, &[]);
        self.crew.wish(self.want.iter().copied());
        let mut open: HashSet<Key> = self.want.iter().copied().collect();
        while !open.is_empty() {
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return false };
            if let Some((k, v)) = self.crew.take(rest) {
                open.remove(&k);
                self.put(k, v, false);
            }
        }
        self.want.clear();
        true
    }
    /// `late`: Es kommt, während man hinsieht
    fn put(&mut self, k: Key, v: Sown, late: bool) {
        let cell = Cell::new(k, &v, &self.sorts, self.n);
        let mut soil = self.soil.lock().unwrap();
        soil.put(k.number(), v.seeds, v.rt, late);
        if self.plan.is_some() || self.dug.is_some() || self.gaps.contains_key(&k) {
            self.weed(&mut soil, k);
        }
        self.have.insert(k, cell);
    }
    /// Größe der Modelle, sobald sie da sind
    fn measure(&self, res: &Resources) {
        let size = |s: &Sort| {
            let m = &res.meshes[*res.mesh_ids.get(&s.model)? as usize];
            Some(m.radius + m.center.length())
        };
        self.soil.lock().unwrap().resize(self.sorts.iter().map(size));
    }
    /// Einmal je Bild, danach [`Self::show`] für jede Kamera. `plan`: Straßen und Häuser, auf denen nichts wächst
    /// `soon`: wo die Kameras gleich sind
    pub fn begin(
        &mut self,
        (eyes, soon): (&[Vec3], &[Vec3]),
        dt: f32,
        s: &Shown,
        res: &Resources,
        plan: Option<&Plan>,
    ) {
        self.n += 1;
        self.measure(res);
        self.soil.lock().unwrap().grow(dt);
        let mut new = 0;
        while new < PORTION
            && let Some((k, v)) = self.crew.take(Duration::ZERO)
        {
            new += v.seeds.len();
            self.put(k, v, self.late);
        }
        let turn = self.n % 8 == 1;
        if turn {
            self.select(eyes, soon);
            self.crew.wish(self.want.iter().copied());
            let (n, mut soil) = (self.n, self.soil.lock().unwrap());
            let long = KEEP[(soil.blocks() > FULL) as usize];
            self.have.retain(|k, c| {
                let keep = c.seen + long > n;
                if !keep {
                    soil.take(k.number());
                }
                keep
            });
        }
        self.give_way(plan);
        if !Arc::ptr_eq(s.cut, &self.cut) {
            self.fell(s.cut);
        }
        if turn || self.limit.len() != eyes.len() || (self.amount - s.amount).abs() > 0.001 {
            (self.amount, self.share) = (s.amount, s.share);
            self.thin(eyes);
        }
        self.ease();
    }
    /// Die Pflanzen, wie Kamera `nr` sie sieht
    pub fn show(&self, nr: usize, s: &Shown, v: &View) -> Growth {
        Growth {
            soil: self.soil.clone(),
            sorts: self.sorts.clone(),
            limit: self.limit[nr],
            // Gemalter Schnee gilt überall, echter dort, wo diese Kamera ist
            snow: v.snow_cover.max(v.snow_least),
            amount: s.amount,
        }
    }
    /// Seit dem letzten Bild gefällt oder nachgewachsen
    fn fell(&mut self, cut: &Arc<HashSet<u64>>) {
        let ids: Vec<u64> = cut.symmetric_difference(&self.cut).copied().collect();
        let (land, flora) = (&*self.land, &*self.flora);
        // Wo ein Haus hinkommt, sind es viele auf einmal
        let all: Vec<(u64, Key, Vec3)> = gather(ids.len(), 8, |part, out| {
            for p in ids[part].iter().filter_map(|id| flora.plant(land, *id)) {
                out.push((p.id, Key::at(ring(flora.kinds[p.kind as usize].desc.far), p.pos.xz()), p.pos));
            }
        });
        let mut near = HashSet::new();
        for (id, k, pos) in all {
            near.insert(k);
            let gaps = self.gaps.entry(k).or_default();
            gaps.retain(|g| *g != pos);
            if cut.contains(&id) {
                gaps.push(pos);
            }
        }
        self.cut = cut.clone();
        let mut soil = self.soil.lock().unwrap();
        near.into_iter().for_each(|k| self.weed(&mut soil, k));
    }
}
