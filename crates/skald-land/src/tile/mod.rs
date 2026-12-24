//! Der Boden in Kacheln: ein Baum, dessen Blätter 25 cm fein sind. Jede Kachel hat gleich viele Punkte, eine doppelt so
//! große ist also halb so fein. Vor dem Wechsel nimmt die feine schon die Gestalt der groben an, siehe `coarse`.
mod topology;
mod tree;

pub use topology::{SKIRT, Topology, bunches, rim, topology};
pub use tree::{Known, Pick, Tree};

use crate::{
    dig::{Dug, uncover},
    land::{Land, Use},
    mask::Facts,
    noise::smooth,
};
use glam::{Vec2, Vec3};

/// Felder je Kante
pub const QUADS: usize = 56;
/// Punkte je Kante
pub const SIDE: usize = QUADS + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub level: u8,
    pub x: i32,
    pub z: i32,
}
impl Key {
    /// Abstand der Punkte. `cell`: der des feinsten
    pub fn cell(self, cell: f32) -> f32 {
        cell * (1u32 << self.level) as f32
    }
    pub fn edge(self, cell: f32) -> f32 {
        self.cell(cell) * QUADS as f32
    }
    pub fn lo(self, cell: f32) -> Vec2 {
        Vec2::new(self.x as f32, self.z as f32) * self.edge(cell)
    }
    pub fn children(self) -> [Key; 4] {
        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| Key {
            level: self.level - 1,
            x: self.x * 2 + a,
            z: self.z * 2 + b,
        })
    }
    pub fn parent(self) -> Key {
        Key { level: self.level + 1, x: self.x.div_euclid(2), z: self.z.div_euclid(2) }
    }
    /// Kachel dieser Stufe an einer Stelle
    pub fn at(p: Vec2, level: u8, cell: f32) -> Key {
        let k = Key { level, x: 0, z: 0 };
        let c = (p / k.edge(cell)).floor();
        Key { x: c.x as i32, z: c.y as i32, ..k }
    }
}
/// Ein Punkt des Bodens
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    /// Höhe hier und auf dem doppelt so groben Gitter
    pub y: f32,
    pub coarse: f32,
    pub normal: Vec3,
    pub coarse_normal: Vec3,
    /// Acht Böden zu je 4 Bit
    pub ground: u32,
    /// Offener Himmel, Nässe, Wald, Wasser: je 0 bis 1
    pub light: f32,
    pub moist: f32,
    pub canopy: f32,
    pub water: f32,
}
#[derive(Clone, Debug)]
pub struct Tile {
    pub key: Key,
    /// Zeilenweise entlang x, `SIDE` × `SIDE`
    pub v: Vec<Corner>,
    pub lo: f32,
    pub hi: f32,
    /// Größte Abweichung vom gröberen Gitter
    pub error: f32,
    /// Felder, in denen eine Höhle den Boden öffnet
    pub holes: Vec<u32>,
}
/// Quadratisches Stück Höhen mit Rand
struct Patch {
    n: usize,
    lo: Vec2,
    step: f32,
    v: Vec<f32>,
}
impl Patch {
    fn new(lo: Vec2, step: f32, quads: usize, margin: usize, f: impl Fn(Vec2) -> f32) -> Self {
        let n = quads + 1 + margin * 2;
        let lo = lo - step * margin as f32;
        let v = (0..n * n).map(|k| f(lo + Vec2::new((k % n) as f32, (k / n) as f32) * step)).collect();
        Self { n, lo, step, v }
    }
    /// Steigung an einem Punkt, der nicht am Rand liegt
    fn slope(&self, i: usize, j: usize) -> Vec2 {
        let k = j * self.n + i;
        Vec2::new(self.v[k + 1] - self.v[k - 1], self.v[k + self.n] - self.v[k - self.n]) / (2.0 * self.step)
    }
    /// Steigung irgendwo darin, zwischen den Punkten gemischt
    fn slope_at(&self, p: Vec2) -> Vec2 {
        let u = ((p - self.lo) / self.step).clamp(Vec2::ONE, Vec2::splat(self.n as f32 - 2.001));
        let (i, j) = (u.x as usize, u.y as usize);
        let t = u - Vec2::new(i as f32, j as f32);
        let (i2, j2) = ((i + 1).min(self.n - 2), (j + 1).min(self.n - 2));
        let a = self.slope(i, j).lerp(self.slope(i2, j), t.x);
        a.lerp(self.slope(i, j2).lerp(self.slope(i2, j2), t.x), t.y)
    }
}
fn normal(g: Vec2) -> Vec3 {
    Vec3::new(-g.x, 1.0, -g.y).normalize()
}
/// So weit liegen die Punkte auseinander, nach denen sich Böden richten: auf allen feinen Stufen gleich, damit beim
/// Wechsel der Kachel nichts umspringt
const BASE: f32 = 2.0;

impl Land {
    /// Eine Kachel ausrechnen. Dauert einige Millisekunden, immer mit demselben Ergebnis
    pub fn tile(&self, key: Key, top: bool) -> Tile {
        self.tile_dug(key, top, None)
    }
    /// Dieselbe Kachel, nachdem jemand gegraben hat
    pub fn tile_dug(&self, key: Key, top: bool, dug: Option<&Dug>) -> Tile {
        let (cell, lo) = (key.cell(self.desc.cell), key.lo(self.desc.cell));
        let wide = cell * 2.0;
        let edge = key.edge(self.desc.cell);
        let dug = dug.filter(|d| d.meets(lo - wide * 1.5, lo + edge + wide * 1.5));
        let by = |p: Vec2, cell: f32| dug.map_or(0.0, |d| d.over(p, cell)[0]);
        let fine = Patch::new(lo, cell, QUADS, 1, |p| self.height(p, cell, Use::Draw) + by(p, cell));
        // Die gröbste Stufe hat nichts über sich
        let coarse =
            (!top).then(|| Patch::new(lo, wide, QUADS / 2, 1, |p| self.height(p, wide, Use::Draw) + by(p, wide)));
        let base = (cell < BASE).then(|| {
            let from = (lo / BASE).floor() * BASE;
            let quads = ((lo.x + edge - from.x) / BASE).ceil() as usize;
            Patch::new(from, BASE, quads.max(1), 1, |p| self.height(p, BASE, Use::Walk))
        });
        let (set, under) = (self.setting(), self.unders());
        let mut t =
            Tile { key, v: Vec::with_capacity(SIDE * SIDE), lo: f32::MAX, hi: f32::MIN, error: 0.0, holes: vec![] };
        for j in 0..SIDE {
            for i in 0..SIDE {
                let p = lo + Vec2::new(i as f32, j as f32) * cell;
                let y = fine.v[(j + 1) * fine.n + i + 1];
                let g = fine.slope(i + 1, j + 1);
                let (cy, cn) = coarse.as_ref().map_or((y, normal(g)), |c| c.between(i, j));
                // Der Boden richtet sich nach dem Land, wie es war: Eine Grube im Wald ist kein Fels, nur weil sie steil ist
                let [up, bare] = dug.map_or([0.0; 2], |d| d.over(p, cell));
                let facts = set.facts_on(p, y - up, base.as_ref().map_or(g, |b| b.slope_at(p)));
                let mut paint = self.paint(p, &facts, cell);
                if bare > 0.0 {
                    uncover(&mut paint, &under, bare);
                }
                let c = Corner {
                    y,
                    coarse: cy,
                    normal: normal(g),
                    coarse_normal: cn,
                    ground: pack(&paint),
                    light: facts.light,
                    moist: facts.moist,
                    canopy: self.canopy(p),
                    water: self.water(p).map_or(0.0, |w| smooth(-0.1, 0.15, w - y)),
                };
                (t.lo, t.hi) = (t.lo.min(y.min(cy)), t.hi.max(y.max(cy)));
                t.error = t.error.max((y - cy).abs());
                t.v.push(c);
            }
        }
        t.holes = self.holes(lo, cell);
        t
    }
    /// Nur die Höhen einer feinsten Kachel, für Füße und Räder
    pub fn footing(&self, key: Key) -> Vec<f32> {
        let (cell, lo) = (key.cell(self.desc.cell), key.lo(self.desc.cell));
        (0..SIDE * SIDE)
            .map(|k| self.height(lo + Vec2::new((k % SIDE) as f32, (k / SIDE) as f32) * cell, cell, Use::Walk))
            .collect()
    }
    /// Alles über eine Stelle, mit dem Gefälle, das auch die Kacheln benutzen
    pub fn quick(&self, p: Vec2) -> Facts {
        let h = self.height(p, 1.0, Use::Walk);
        self.setting().facts(p, h)
    }
}
impl Patch {
    /// Höhe und Normale des groben Gitters an einem Punkt des feinen. Dazwischen liegt er auf einer Kante der groben
    /// Dreiecke, deren Diagonale von (0, 0) nach (1, 1) läuft
    fn between(&self, i: usize, j: usize) -> (f32, Vec3) {
        let (a, b) = ((i / 2 + 1, j / 2 + 1), (i.div_ceil(2) + 1, j.div_ceil(2) + 1));
        let h = |p: (usize, usize)| self.v[p.1 * self.n + p.0];
        let n = |p: (usize, usize)| normal(self.slope(p.0, p.1));
        ((h(a) + h(b)) * 0.5, (n(a) + n(b)).normalize())
    }
}
/// Anteile auf je 4 Bit, zusammen genau 15
pub(crate) fn pack(w: &[f32; 8]) -> u32 {
    let mut n: [u32; 8] = std::array::from_fn(|k| (w[k] * 15.0) as u32);
    let mut left = 15u32.saturating_sub(n.iter().sum());
    while left > 0 {
        // Der Rest geht dorthin, wo am meisten abgeschnitten wurde
        let k = (0..8).max_by(|a, b| (w[*a] * 15.0 - n[*a] as f32).total_cmp(&(w[*b] * 15.0 - n[*b] as f32)));
        n[k.unwrap_or(0)] += 1;
        left -= 1;
    }
    n.iter().enumerate().fold(0, |o, (k, v)| o | v.min(&15) << (k * 4))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::valley;
    #[test]
    fn neighbours_and_parents_fit() {
        let l = valley();
        let k = Key { level: 1, x: 2, z: -3 };
        let (a, b, up) = (l.tile(k, false), l.tile(Key { x: 3, ..k }, false), l.tile(k.parent(), false));
        for j in 0..SIDE {
            let (p, q) = (&a.v[j * SIDE + QUADS], &b.v[j * SIDE]);
            assert_eq!((p.y, p.coarse, p.ground), (q.y, q.coarse, q.ground));
        }
        // x ist gerade und z ungerade: diese Kachel ist die untere linke Ecke ihrer größeren
        for j in (0..SIDE).step_by(2) {
            for i in (0..SIDE).step_by(2) {
                let big = &up.v[(j / 2 + QUADS / 2) * SIDE + i / 2];
                let small = &a.v[j * SIDE + i];
                assert!((big.y - small.coarse).abs() < 1e-3 && big.normal.dot(small.coarse_normal) > 0.9999);
            }
        }
        assert!(a.lo < a.hi && a.v.iter().all(|c| (0..8).map(|k| c.ground >> (k * 4) & 15).sum::<u32>() == 15));
    }
    #[test]
    fn shares_always_add_up() {
        assert_eq!(pack(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), 15);
        let n = pack(&[0.33, 0.33, 0.34, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!((0..8).map(|k| n >> (k * 4) & 15).sum::<u32>(), 15);
    }
}
