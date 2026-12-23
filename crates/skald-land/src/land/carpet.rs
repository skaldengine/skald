//! Höhen für Füße, Räder und kurze Strahlen: Wer dort läuft, fragt in jedem Bild dieselben Stellen. Gemerkt werden
//! kleine Stücke des feinsten Gitters. Was herauskommt, hängt nie davon ab, was gerade gemerkt ist.
use super::{Land, Use};
use glam::{Vec2, Vec3};
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
    sync::{Arc, Mutex},
};

/// Felder je Kante eines Stücks
const N: usize = 8;
const SHARDS: usize = 16;
/// Stücke je Fach, zusammen rund 3 MB
const MOST: usize = 512;

/// Die Schlüssel sind schon gut gemischt
#[derive(Default)]
pub struct Plain(u64);
impl Hasher for Plain {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        b.iter().for_each(|b| self.0 = self.0.rotate_left(8) ^ *b as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = v;
    }
}
type Piece = Arc<[f32; (N + 1) * (N + 1)]>;
type Shard = HashMap<u64, Piece, BuildHasherDefault<Plain>>;

pub struct Carpet {
    cell: f32,
    shards: [Mutex<Shard>; SHARDS],
}
impl Carpet {
    /// `cell`: Abstand der Punkte
    pub fn new(cell: f32) -> Self {
        Self { cell, shards: Default::default() }
    }
    fn piece(&self, l: &Land, x: i32, z: i32) -> Piece {
        let key = ((x as u32 as u64) << 32 | z as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let shard = &self.shards[(key >> 60) as usize % SHARDS];
        if let Some(p) = shard.lock().unwrap().get(&key) {
            return p.clone();
        }
        // Gerechnet wird ohne das Schloss: Zwei zugleich kommen auf dasselbe
        let cell = self.cell;
        let lo = Vec2::new(x as f32, z as f32) * N as f32;
        let at = |k: usize| (lo + Vec2::new((k % (N + 1)) as f32, (k / (N + 1)) as f32)) * cell;
        let p: Piece = Arc::new(std::array::from_fn(|k| l.height(at(k), cell, Use::Walk)));
        let mut s = shard.lock().unwrap();
        if s.len() >= MOST {
            s.clear();
        }
        s.insert(key, p.clone());
        p
    }
    pub fn at(&self, l: &Land, p: Vec2) -> f32 {
        let q = p / self.cell;
        let c = q.floor();
        let (x, z) = (c.x as i32, c.y as i32);
        let n = N as i32;
        let v = self.piece(l, x.div_euclid(n), z.div_euclid(n));
        let k = z.rem_euclid(n) as usize * (N + 1) + x.rem_euclid(n) as usize;
        let f = q - c;
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        mix(mix(v[k], v[k + 1], f.x), mix(v[k + N + 1], v[k + N + 2], f.x), f.y)
    }
    pub fn normal(&self, l: &Land, p: Vec2) -> Vec3 {
        let e = self.cell;
        let h = |x: f32, z: f32| self.at(l, p + Vec2::new(x, z));
        Vec3::new(h(-e, 0.0) - h(e, 0.0), 2.0 * e, h(0.0, -e) - h(0.0, e)).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remembered_or_not_it_is_the_same() {
        let l = crate::land::tests::valley();
        let (a, b) = (Carpet::new(0.25), Carpet::new(0.25));
        let at = |k: i32| Vec2::new((k * 37 % 800) as f32 * 1.13 - 400.0, (k * 91 % 800) as f32 * 1.07 - 400.0);
        (0..3000).for_each(|k| assert!(a.at(&l, at(k)).is_finite()));
        for k in (0..3000).rev().step_by(7) {
            assert_eq!(a.at(&l, at(k)), b.at(&l, at(k)));
        }
        // Auf den Punkten des Gitters stimmt es genau, dazwischen fast
        let p = Vec2::new(-13.25, 77.5);
        assert!((a.at(&l, p) - l.height(p, 0.25, Use::Walk)).abs() < 1e-3);
        let q = p + 0.11;
        assert!(
            (a.at(&l, q) - l.height(q, 0.25, Use::Walk)).abs() < 0.08,
            "{} {}",
            a.at(&l, q),
            l.height(q, 0.25, Use::Walk)
        );
        assert!(a.normal(&l, p).y > 0.2);
    }
}
