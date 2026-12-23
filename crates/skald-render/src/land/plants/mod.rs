//! Bewuchs eines Landes im Bild: Stücke kommen neben dem Spiel, kleine Pflanzen nur nahe der Kamera, große weit weg.
//! Sie liegen auf der Karte, und die sucht heraus, was zu sehen ist, siehe `fields/meadow.rs`.
mod cell;
mod sow;
mod way;

use super::crew::Crew;
use crate::{
    Plan,
    fields::{Growth, Soil, Sort},
    res::Resources,
};
use anyhow::Result;
use cell::{Cell, limit};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Flora, Land};
use sow::{Sower, Sown};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Kante eines Stücks und bis zu welcher Sichtweite seine Arten reichen. Das erste ist das Gras
const RINGS: [(f32, f32); 5] = [(16.0, 0.0), (32.0, 100.0), (64.0, 320.0), (128.0, 1000.0), (256.0, f32::MAX)];
/// Mehr davon stehen nicht zugleich um die Kamera, die fernsten bleiben weg: Gras, alles andere, davon für Strahlen
const MOST: [f32; 3] = [20_000.0, 30_000.0, 14_000.0];
/// Dieser Anteil des Wegs zur neuen Grenze je Bild. Springt die Kamera oder fehlt mehr als [`LEAP`], gilt sie sofort
const EASE: f32 = 0.08;
const LEAP: f32 = 0.3;
/// So weit kommt keine Kamera zwischen zwei Blicken, ohne zu springen
const JUMP: f32 = 40.0;
/// Weiter als so wächst kein Gras: Jedes sichtbare Stück ist eine Zeile in der Tabelle der Dinge
const GRASS: f32 = 75.0;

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
    pub snow: f32,
    /// Anteil der kleinen Pflanzen, 0 bis 1
    pub amount: f32,
    /// Gefällte und gepflückte
    pub cut: &'a HashSet<u64>,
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
    /// Anteil des Grases beim letzten Bild
    amount: f32,
    /// Gefällte, und in welchem Stück sie wo standen
    cut: HashSet<u64>,
    gaps: HashMap<Key, Vec<Vec3>>,
    /// Straßen und Häuser, auf denen nichts wächst
    plan: Option<Plan>,
    want: Vec<Key>,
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
            cut: HashSet::new(),
            gaps: HashMap::new(),
            plan: None,
            want: vec![],
            n: 0,
        }))
    }
    pub fn missing(&self) -> usize {
        self.want.len()
    }
    pub fn count(&self) -> usize {
        self.soil.lock().unwrap().count()
    }
    fn select(&mut self, eyes: &[Vec3]) {
        self.want.clear();
        eyes.iter().for_each(|e| self.look_around(e.xz()));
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
        self.select(eyes);
        self.crew.wish(self.want.iter().copied());
        let mut open: HashSet<Key> = self.want.iter().copied().collect();
        while !open.is_empty() {
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return false };
            if let Some((k, v)) = self.crew.take(rest) {
                open.remove(&k);
                self.put(k, v);
            }
        }
        self.want.clear();
        true
    }
    fn put(&mut self, k: Key, v: Sown) {
        let cell = Cell::new(k, &v, &self.sorts, self.n);
        let mut soil = self.soil.lock().unwrap();
        soil.put(k.number(), v.seeds, v.rt);
        if self.plan.is_some() || self.gaps.contains_key(&k) {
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
    pub fn begin(&mut self, eyes: &[Vec3], s: &Shown, res: &Resources, plan: Option<&Plan>) {
        self.n += 1;
        self.measure(res);
        while let Some((k, v)) = self.crew.take(Duration::ZERO) {
            self.put(k, v);
        }
        let turn = self.n % 8 == 1;
        if turn {
            self.select(eyes);
            self.crew.wish(self.want.iter().copied());
            let (n, mut soil) = (self.n, self.soil.lock().unwrap());
            self.have.retain(|k, c| {
                let keep = c.seen + 240 > n;
                if !keep {
                    soil.take(k.number());
                }
                keep
            });
        }
        self.give_way(plan);
        if *s.cut != self.cut {
            self.fell(s.cut);
        }
        if turn || self.limit.len() != eyes.len() || (self.amount - s.amount).abs() > 0.001 {
            self.amount = s.amount;
            self.thin(eyes);
        }
        self.ease();
    }
    /// Die Pflanzen, wie Kamera `nr` sie sieht
    pub fn show(&self, nr: usize, s: &Shown) -> Growth {
        Growth {
            soil: self.soil.clone(),
            sorts: self.sorts.clone(),
            limit: self.limit[nr],
            snow: s.snow,
            amount: s.amount,
        }
    }
    /// Seit dem letzten Bild gefällt oder nachgewachsen
    fn fell(&mut self, cut: &HashSet<u64>) {
        let mut near = HashSet::new();
        for id in cut.symmetric_difference(&self.cut) {
            let Some(p) = self.flora.plant(&self.land, *id) else { continue };
            let k = Key::at(ring(self.flora.kinds[p.kind as usize].desc.far), p.pos.xz());
            let gone = cut.contains(id);
            near.insert(k);
            let gaps = self.gaps.entry(k).or_default();
            gaps.retain(|g| *g != p.pos);
            if gone {
                gaps.push(p.pos);
            }
        }
        self.cut.clone_from(cut);
        let mut soil = self.soil.lock().unwrap();
        near.into_iter().for_each(|k| self.weed(&mut soil, k));
    }
    /// Damit nicht zu viele stehen, endet alles etwas näher
    fn thin(&mut self, eyes: &[Vec3]) {
        // Jedes Bild eines geteilten Bildschirms ist kleiner und kommt mit weniger aus, eine schwache Karte ebenso
        let share = 1.0 / (eyes.len() as f32).sqrt();
        let trees = MOST[2] + (MOST[1] - MOST[2]) * self.amount;
        let amount = self.amount;
        let cells = |grass: bool| self.have.iter().filter(move |c| (c.0.ring == 0) == grass).map(|c| c.1);
        // Eine neue Kamera hat noch keine Grenze, die sich verschieben könnte
        self.limit.resize(eyes.len(), [0.0; 3]);
        self.goal.resize(eyes.len(), ([0.0; 3], Vec3::INFINITY));
        for (((goal, stood), now), eye) in self.goal.iter_mut().zip(&mut self.limit).zip(eyes) {
            let want = [
                limit(cells(true), *eye, MOST[0] * share, |d| thin(d) * amount),
                limit(cells(false), *eye, trees * share, |_| 1.0),
                limit(cells(false).filter(|c| c.rt), *eye, MOST[2] * share, |_| 1.0),
            ];
            // Kleine Schwankungen sähe man nur als Unruhe am Rand
            if want.iter().zip(&*goal).any(|(a, b)| (a - b).abs() > 0.02 * b) {
                *goal = want;
            }
            let leap = want.iter().zip(&*now).any(|(a, b)| (a - b).abs() > LEAP * a);
            if leap || stood.distance(*eye) >= JUMP {
                *now = *goal;
            }
            *stood = *eye;
        }
    }
    /// Die Grenzen wandern, sonst wüchse und schrumpfte alles an ihrem Rand auf einen Schlag
    fn ease(&mut self) {
        for (now, (goal, _)) in self.limit.iter_mut().zip(&self.goal) {
            for (a, b) in now.iter_mut().zip(goal) {
                *a = if (*a - b).abs() < 0.002 * b { *b } else { *a + (b - *a) * EASE };
            }
        }
    }
}
/// Weiter weg steht Gras dünner, wie in `look` in shaders/fields.slang
fn thin(d: f32) -> f32 {
    (1.35 - d * 1.2).min(1.0)
}
