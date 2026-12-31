use super::{Land, Use};
use glam::{Vec2, Vec3};
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

const N: usize = 8;
const SHARDS: usize = 16;
const MOST: usize = 512;
const OPEN: u32 = u32::MAX;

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
type Piece = Arc<[AtomicU32; (N + 1) * (N + 1)]>;
type Shard = HashMap<u64, Piece, BuildHasherDefault<Plain>>;

pub struct Carpet {
    cell: f32,
    shards: [Mutex<Shard>; SHARDS],
}
impl Carpet {
    pub fn new(cell: f32) -> Self {
        Self { cell, shards: Default::default() }
    }
    fn piece(&self, x: i32, z: i32) -> Piece {
        let key = ((x as u32 as u64) << 32 | z as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut s = self.shards[(key >> 60) as usize % SHARDS].lock().unwrap();
        if let Some(p) = s.get(&key) {
            return p.clone();
        }
        if s.len() >= MOST {
            s.clear();
        }
        let p: Piece = Arc::new([const { AtomicU32::new(OPEN) }; (N + 1) * (N + 1)]);
        s.insert(key, p.clone());
        p
    }
    pub fn at(&self, l: &Land, p: Vec2) -> f32 {
        let q = p / self.cell;
        let c = q.floor();
        let (x, z) = (c.x as i32, c.y as i32);
        let n = N as i32;
        let (i, j) = (x.div_euclid(n), z.div_euclid(n));
        let piece = self.piece(i, j);
        let v = |k: usize| {
            let known = piece[k].load(Relaxed);
            if known != OPEN {
                return f32::from_bits(known);
            }
            let corner = Vec2::new(i as f32, j as f32) * N as f32;
            let corner = corner + Vec2::new((k % (N + 1)) as f32, (k / (N + 1)) as f32);
            let h = height(l, corner * self.cell, self.cell);
            piece[k].store(h.to_bits(), Relaxed);
            h
        };
        let k = z.rem_euclid(n) as usize * (N + 1) + x.rem_euclid(n) as usize;
        let f = q - c;
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        mix(mix(v(k), v(k + 1), f.x), mix(v(k + N + 1), v(k + N + 2), f.x), f.y)
    }
    pub fn normal(&self, l: &Land, p: Vec2) -> Vec3 {
        let e = self.cell;
        let h = |x: f32, z: f32| self.at(l, p + Vec2::new(x, z));
        Vec3::new(h(-e, 0.0) - h(e, 0.0), 2.0 * e, h(0.0, -e) - h(0.0, e)).normalize()
    }
}
fn height(l: &Land, p: Vec2, cell: f32) -> f32 {
    #[cfg(test)]
    tests::ASKED.with(|a| a.set(a.get() + 1));
    l.height(p, cell, Use::Walk)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        pub static ASKED: Cell<usize> = const { Cell::new(0) };
    }
    fn whole(l: &Land, cell: f32, p: Vec2) -> f32 {
        let q = p / cell;
        let c = q.floor();
        let n = N as f32;
        let lo = (c / n).floor();
        let v: Vec<f32> = (0..(N + 1) * (N + 1))
            .map(|k| (lo * n + Vec2::new((k % (N + 1)) as f32, (k / (N + 1)) as f32)) * cell)
            .map(|p| l.height(p, cell, Use::Walk))
            .collect();
        let at = c - lo * n;
        let k = at.y as usize * (N + 1) + at.x as usize;
        let f = q - c;
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        mix(mix(v[k], v[k + 1], f.x), mix(v[k + N + 1], v[k + N + 2], f.x), f.y)
    }
    #[test]
    fn a_place_asks_for_its_own_corners_and_gets_the_height_of_the_whole_piece() {
        let l = crate::land::tests::valley();
        let c = Carpet::new(0.2);
        let at = |k: i32| Vec2::new((k * 37 % 800) as f32 * 1.13 - 400.0, (k * 91 % 800) as f32 * 1.07 - 400.0);
        ASKED.set(0);
        for k in 0..400 {
            let (p, e) = (at(k), 0.2);
            let h = |x: f32, z: f32| whole(&l, 0.2, p + Vec2::new(x, z));
            let n = Vec3::new(h(-e, 0.0) - h(e, 0.0), 2.0 * e, h(0.0, -e) - h(0.0, e)).normalize();
            assert_eq!(c.at(&l, p).to_bits(), h(0.0, 0.0).to_bits(), "{p}");
            assert_eq!(c.normal(&l, p).to_array().map(f32::to_bits), n.to_array().map(f32::to_bits), "{p}");
        }
        assert!(ASKED.get() <= 400 * 16, "{} heights for 400 places", ASKED.get());
        ASKED.set(0);
        (0..400).for_each(|k| assert!(c.at(&l, at(k)).is_finite()));
        assert_eq!(ASKED.get(), 0);
    }
    #[test]
    fn remembered_or_not_it_is_the_same() {
        let l = crate::land::tests::valley();
        let (a, b) = (Carpet::new(0.25), Carpet::new(0.25));
        let at = |k: i32| Vec2::new((k * 37 % 800) as f32 * 1.13 - 400.0, (k * 91 % 800) as f32 * 1.07 - 400.0);
        (0..3000).for_each(|k| assert!(a.at(&l, at(k)).is_finite()));
        for k in (0..3000).rev().step_by(7) {
            assert_eq!(a.at(&l, at(k)), b.at(&l, at(k)));
        }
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
