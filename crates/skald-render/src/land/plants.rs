//! Bewuchs eines Landes im Bild: Stücke kommen neben dem Spiel, kleine Pflanzen nur nahe der Kamera, große weit weg.
use super::crew::Crew;
use crate::view::{I_WIND, Instance};
use anyhow::Result;
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use skald_land::{Flora, Land, flora::Plant};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

/// Kante eines Stücks und bis zu welcher Sichtweite seine Arten reichen. Das erste ist das Gras
const RINGS: [(f32, f32); 5] = [(16.0, 0.0), (32.0, 100.0), (64.0, 320.0), (128.0, 1000.0), (256.0, f32::MAX)];
/// Mehr davon stehen nicht zugleich im Bild, die fernsten bleiben weg
const MOST: [usize; 2] = [14000, 14000];
/// Weiter als so wächst kein Gras, solange jeder Halm ein eigenes Ding ist
const GRASS: f32 = 40.0;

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
/// Eine Pflanze, fertig zum Hinstellen
struct Sown {
    id: u64,
    xform: Mat4,
    kind: u16,
    model: u16,
    variation: f32,
    far: f32,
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
    have: HashMap<Key, (Vec<Sown>, u64)>,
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
        let (l, f) = (land.clone(), flora.clone());
        let n = std::thread::available_parallelism().map_or(4, |n| n.get());
        let crew = Crew::new("plants", (n / 4).clamp(2, 4), move |k| sow(&l, &f, k))?;
        Ok(Some(Self { flora: flora.clone(), reach, crew, have: HashMap::new(), want: vec![], n: 0 }))
    }
    pub fn missing(&self) -> usize {
        self.want.len()
    }
    pub fn count(&self) -> usize {
        self.have.values().map(|c| c.0.len()).sum()
    }
    fn select(&mut self, eye: Vec2) {
        self.want.clear();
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
                        Some(c) => c.1 = self.n,
                        None => self.want.push(k),
                    }
                }
            }
        }
        let reach = self.reach;
        self.want.sort_by(|a, b| {
            let d = |k: &Key| k.distance(eye) / reach[k.ring as usize];
            d(a).total_cmp(&d(b)).then(a.cmp(b))
        });
    }
    /// Warten, bis alles um diese Stelle da ist
    pub fn arrive(&mut self, eye: Vec3, limit: Duration) -> bool {
        let t = Instant::now();
        self.select(eye.xz());
        self.crew.wish(self.want.iter().copied());
        let mut open: HashSet<Key> = self.want.iter().copied().collect();
        while !open.is_empty() {
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return false };
            if let Some((k, v)) = self.crew.take(rest) {
                open.remove(&k);
                self.have.insert(k, (v, self.n));
            }
        }
        self.want.clear();
        true
    }
    pub fn frame(&mut self, eye: Vec3, s: &Shown, mesh: &HashMap<String, u32>, out: &mut Vec<Instance>) {
        self.n += 1;
        while let Some((k, v)) = self.crew.take(Duration::ZERO) {
            self.have.insert(k, (v, self.n));
        }
        if self.n % 8 == 1 {
            self.select(eye.xz());
            self.crew.wish(self.want.iter().copied());
            let n = self.n;
            self.have.retain(|_, c| c.1 + 240 > n);
        }
        for (part, most) in MOST.into_iter().enumerate() {
            self.show((part == 0, most), eye, s, mesh, out);
        }
    }
    fn show(
        &self,
        (grass, most): (bool, usize),
        eye: Vec3,
        s: &Shown,
        mesh: &HashMap<String, u32>,
        out: &mut Vec<Instance>,
    ) {
        let find = |m: &String| mesh.get(m).map(|i| (*i, (s.cards)(m)));
        let models: Vec<Vec<Option<(u32, bool)>>> = if grass {
            self.flora.grasses.iter().map(|g| g.desc.models.iter().map(find).collect()).collect()
        } else {
            self.flora.kinds.iter().map(|k| k.desc.models.iter().map(find).collect()).collect()
        };
        // 1 = an der Grenze, ab der sie verschwindet
        let mut all: Vec<(f32, &Sown)> = vec![];
        let mut cells: Vec<_> = self.have.iter().filter(|c| (c.0.ring == 0) == grass).collect();
        cells.sort_by_key(|c| *c.0);
        for p in cells.iter().flat_map(|c| &c.1.0) {
            let d = p.xform.w_axis.truncate().distance(eye) / p.far;
            if d < 1.0 && (s.cut.is_empty() || !s.cut.contains(&p.id)) {
                // Weiter weg stehen kleine Pflanzen dünner
                let thin = if grass { (1.35 - d * 1.2).min(1.0) * s.amount } else { 1.0 };
                if p.variation < thin {
                    all.push((d, p));
                }
            }
        }
        let mut limit = 1.0f32;
        if all.len() > most {
            limit = all.select_nth_unstable_by(most, |a, b| a.0.total_cmp(&b.0)).1.0.max(1e-3);
            all.truncate(most);
        }
        for (d, p) in all {
            let Some((mesh, cards)) = models[p.kind as usize][p.model as usize] else { continue };
            // Kurz vor der Grenze schrumpfen, sonst springt es ins Bild
            let size = ((1.0 - d / limit) * 7.0).min(1.0);
            let mut i = Instance::new(mesh, p.xform * Mat4::from_scale(Vec3::splat(size.max(0.02))));
            (i.variation, i.snow) = (p.variation, s.snow);
            let (wind, detail);
            (wind, i.rt, i.tint, detail) = if grass {
                let g = &self.flora.grasses[p.kind as usize].desc;
                (true, false, dyed(g.tint), g.detail)
            } else {
                let k = &self.flora.kinds[p.kind as usize].desc;
                (k.wind, k.rt, dyed(k.tint), k.detail)
            };
            if wind {
                i.flags |= I_WIND;
            }
            // Dünne Blätter verschwinden in groben Stufen, und große Lappen statt Laub sieht man weit
            i.lod_bias = detail * if cards { 1.5 } else { 1.0 };
            out.push(i);
        }
    }
}
/// Farbe eines Dings: Der vierte Wert sagt, wie stark sie wirkt
fn dyed(t: [f32; 3]) -> [f32; 4] {
    [t[0], t[1], t[2], (t != [1.0; 3]) as u8 as f32]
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
        xform: Mat4::from_scale_rotation_translation(Vec3::splat(p.scale), rot, p.pos),
        kind: p.kind,
        model: p.model,
        variation,
        far: far * (0.7 + 0.3 * variation),
    }
}
