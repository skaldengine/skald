//! Bewuchs eines Landes im Bild: Stücke kommen neben dem Spiel, kleine Pflanzen nur nahe der Kamera, große weit weg.
mod cell;
mod stand;
mod way;

use super::crew::Crew;
use crate::view::{Camera, Instance, Plan};
use anyhow::Result;
use cell::{Cell, Sown, limit};
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use skald_land::{Flora, Land, flora::Plant};
use stand::{Models, Stand, thin};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

/// Kante eines Stücks und bis zu welcher Sichtweite seine Arten reichen. Das erste ist das Gras
const RINGS: [(f32, f32); 5] = [(16.0, 0.0), (32.0, 100.0), (64.0, 320.0), (128.0, 1000.0), (256.0, f32::MAX)];
/// Mehr davon stehen nicht zugleich im Bild, die fernsten bleiben weg
const MOST: [usize; 2] = [14000, 14000];
/// Weiter als so wächst kein Gras: Jedes Stück ist ein eigenes Ding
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
    fn distance(self, p: Vec2) -> f32 {
        let h = RINGS[self.ring as usize].0 * 0.5;
        ((p - self.lo() - h).abs() - h).max(Vec2::ZERO).length()
    }
}
/// Was der Aufrufer über die Modelle weiß
pub struct Shown<'a> {
    /// Hat ausgeschnittene Blätter
    pub cards: &'a dyn Fn(&str) -> bool,
    pub snow: f32,
    /// Anteil der kleinen Pflanzen, 0 bis 1
    pub amount: f32,
    /// Gefällte und gepflückte
    pub cut: &'a HashSet<u64>,
}
pub struct Plants {
    flora: Arc<Flora>,
    /// Sichtweite je Ring, 0 = nichts zu tun
    reach: [f32; 5],
    crew: Crew<Key, Vec<Sown>>,
    have: BTreeMap<Key, Cell>,
    /// Netze der Arten, erst Gras, dann Pflanzen
    models: [Vec<Models>; 2],
    /// Bis zu welchem Teil ihrer Sichtweite sie stehen, je Kamera, siehe `cell::limit`
    limit: Vec<[f32; 2]>,
    /// Schnee, Anteil des Grases, Zahl der Gefällten beim letzten Bild
    was: (f32, f32, usize),
    /// Zählt, was alle Stücke zugleich ändert
    mark: u64,
    want: Vec<Key>,
    /// Kennung und Fassung des Plans einer Stadt, der schon berücksichtigt ist
    open: (u64, u64),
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
        let (l, f) = (land.clone(), flora.clone());
        let n = std::thread::available_parallelism().map_or(4, |n| n.get());
        let crew = Crew::new("plants", (n / 4).clamp(2, 4), move |k| sow(&l, &f, k))?;
        Ok(Some(Self {
            flora: flora.clone(),
            reach,
            crew,
            have: BTreeMap::new(),
            models: Default::default(),
            limit: vec![],
            was: (0.0, 0.0, 0),
            mark: 0,
            want: vec![],
            open: (0, 0),
            n: 0,
        }))
    }
    pub fn missing(&self) -> usize {
        self.want.len()
    }
    pub fn count(&self) -> usize {
        self.have.values().map(|c| c.sown.len()).sum()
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
    pub fn arrive(&mut self, eyes: &[Vec3], limit: Duration) -> bool {
        let t = Instant::now();
        self.select(eyes);
        self.crew.wish(self.want.iter().copied());
        let mut open: HashSet<Key> = self.want.iter().copied().collect();
        while !open.is_empty() {
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return false };
            if let Some((k, v)) = self.crew.take(rest) {
                open.remove(&k);
                self.have.insert(k, Cell::new(k, v, self.n));
            }
        }
        self.want.clear();
        true
    }
    /// Einmal je Bild, danach [`Self::show`] für jede Kamera. `plan`: Straßen und Häuser, auf denen nichts wächst
    pub fn begin(&mut self, eyes: &[Vec3], s: &Shown, mesh: &HashMap<String, u32>, plan: Option<&Plan>) {
        self.n += 1;
        let n = self.n;
        while let Some((k, v)) = self.crew.take(Duration::ZERO) {
            self.have.insert(k, Cell::new(k, v, n));
        }
        if n % 8 == 1 {
            self.select(eyes);
            self.crew.wish(self.want.iter().copied());
            self.have.retain(|_, c| c.seen + 240 > n);
            self.have.values_mut().for_each(|c| c.rest(n));
        }
        self.look(eyes, s, mesh);
        self.give_way(plan);
    }
    /// Die Pflanzen für Kamera `nr`
    pub fn show(&mut self, nr: usize, (c, plan): (&Camera, Option<&Plan>), s: &Shown, out: &mut Vec<Instance>) {
        let (n, eye) = (self.n, c.pos);
        let Self { have, flora, models, limit, reach, mark, .. } = self;
        let limit = limit[nr];
        for (k, cell) in have {
            let part = (k.ring > 0) as usize;
            let far = reach[k.ring as usize] * limit[part];
            if !cell.visible(c, k.ring, far) {
                continue;
            }
            let stand = Stand { flora, models: &models[part], grass: part == 0, limit: limit[part], eye, s, plan };
            let list = cell.show((nr, eye), (*mark, limit[part]), far * 0.012, n, |all, out| stand.put(all, out));
            out.extend_from_slice(list);
        }
    }
    /// Was für alle Stücke gilt. Ändert es sich, werden alle neu hingestellt
    fn look(&mut self, eyes: &[Vec3], s: &Shown, mesh: &HashMap<String, u32>) {
        let find = |m: &String| mesh.get(m).map(|i| (*i, (s.cards)(m)));
        let of = |m: &Vec<String>| m.iter().map(find).collect::<Vec<_>>();
        let models = [
            self.flora.grasses.iter().map(|g| of(&g.desc.models)).collect::<Vec<_>>(),
            self.flora.kinds.iter().map(|k| of(&k.desc.models)).collect(),
        ];
        let (snow, amount, cut) = self.was;
        let mut new = models != self.models || cut != s.cut.len();
        new |= (snow - s.snow).abs() > 0.01 || (amount - s.amount).abs() > 0.001;
        let fresh = self.limit.len() != eyes.len();
        self.limit.resize(eyes.len(), [1.0; 2]);
        if new || fresh || self.n % 8 == 1 {
            // Jedes Bild eines geteilten Bildschirms ist kleiner und kommt mit weniger aus
            let most = MOST.map(|m| (m as f32 / (eyes.len() as f32).sqrt()) as usize);
            let cells = |grass: bool| self.have.iter().filter(move |c| (c.0.ring == 0) == grass).map(|c| c.1);
            for (now, eye) in self.limit.iter_mut().zip(eyes) {
                let grass = limit(cells(true), *eye, most[0], |d| thin(d) * s.amount);
                let want = [grass, limit(cells(false), *eye, most[1], |_| 1.0)];
                let far = |a: f32, b: f32| (a - b).abs() > 0.02 * b;
                if far(want[0], now[0]) || far(want[1], now[1]) {
                    *now = want;
                }
            }
        }
        if new {
            (self.models, self.was) = (models, (s.snow, s.amount, s.cut.len()));
            self.mark += 1;
        }
    }
}
fn sow(land: &Land, flora: &Flora, k: Key) -> Vec<Sown> {
    let (lo, edge) = (k.lo(), RINGS[k.ring as usize].0);
    let mut out = vec![];
    if k.ring == 0 {
        for g in 0..flora.grasses.len() {
            let far = flora.grasses[g].desc.far.min(GRASS);
            out.extend(flora.grass(land, g, lo, edge).iter().map(|p| sown(p, far)));
        }
        return out;
    }
    let own = |f: &skald_land::flora::Kind| ring(f.desc.far) == k.ring as usize;
    for p in flora.some(land, lo, lo + edge, &own, &HashSet::new()) {
        out.push(sown(&p, flora.kinds[p.kind as usize].desc.far));
    }
    out
}
fn sown(p: &Plant, far: f32) -> Sown {
    let up = Vec3::new(p.lean.x, (1.0 - p.lean.length_squared()).max(0.05).sqrt(), p.lean.y).normalize();
    let rot = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_euler(EulerRot::YXZ, p.yaw.to_radians(), 0.0, 0.0);
    // Aus Drehung und Nummer, damit dieselbe Pflanze immer gleich aussieht
    let variation = (p.yaw * 7.31 + (p.id % 1009) as f32 * 0.618).fract();
    Sown {
        id: p.id,
        xform: Mat4::from_scale_rotation_translation(p.size(), rot, p.pos),
        kind: p.kind,
        model: p.model,
        variation,
        hue: p.hue,
        far: far * (0.7 + 0.3 * variation),
    }
}
