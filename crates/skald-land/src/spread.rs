use crate::way::Way;
use glam::Vec2;
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

const LEAST: f32 = 64.0;
const EDGE: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Mixed(u64);
impl Hasher for Mixed {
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
fn key(x: i32, z: i32) -> u64 {
    let k = ((x as u32 as u64) << 32 | z as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    k ^ k >> 32
}

#[derive(Clone, Debug)]
pub(crate) struct Spread {
    cell: f32,
    cells: HashMap<u64, Vec<u32>, BuildHasherDefault<Mixed>>,
}
impl Default for Spread {
    fn default() -> Self {
        Self::for_reach(0.0)
    }
}
impl Spread {
    pub fn for_reach(most: f32) -> Self {
        Self { cell: LEAST.max(most * 0.25), cells: HashMap::default() }
    }
    pub fn of<'a>(all: impl Iterator<Item = (usize, &'a Way, f32)> + Clone) -> Self {
        let mut s = Self::for_reach(all.clone().map(|a| a.2).fold(0.0, f32::max));
        all.for_each(|(i, way, reach)| s.add(i, way, reach));
        s
    }
    pub fn add(&mut self, i: usize, way: &Way, reach: f32) {
        let (cell, i) = (self.cell, i as u32);
        for (mid, r) in way.circles() {
            let r = r + reach + EDGE;
            let (a, b) = self.square(mid, r);
            for z in a.1..=b.1 {
                for x in a.0..=b.0 {
                    let lo = Vec2::new(x as f32, z as f32) * cell;
                    if mid.clamp(lo, lo + cell).distance_squared(mid) > r * r {
                        continue;
                    }
                    let list = self.cells.entry(key(x, z)).or_default();
                    if let Err(k) = list.binary_search(&i) {
                        list.insert(k, i);
                    }
                }
            }
        }
    }
    fn square(&self, mid: Vec2, r: f32) -> ((i32, i32), (i32, i32)) {
        let (a, b) = (((mid - r) / self.cell).floor(), ((mid + r) / self.cell).floor());
        ((a.x as i32, a.y as i32), (b.x as i32, b.y as i32))
    }
    pub fn at(&self, p: Vec2) -> &[u32] {
        let c = (p / self.cell).floor();
        self.cells.get(&key(c.x as i32, c.y as i32)).map_or(&[], |v| v)
    }
    pub fn around(&self, mid: Vec2, r: f32) -> impl Iterator<Item = u32> + '_ {
        let (a, b) = self.square(mid, r);
        let cells = (a.1..=b.1).flat_map(move |z| (a.0..=b.0).map(move |x| key(x, z)));
        cells.filter_map(move |k| self.cells.get(&k)).flatten().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::{hash, next};

    fn ways() -> Vec<(Way, f32)> {
        let one = |k: i32| {
            let mut dice = hash(k, 5, 11);
            let mut at = Vec2::new(next(&mut dice) - 0.5, next(&mut dice) - 0.5) * 3000.0;
            let row = (0..3 + k % 9).map(|_| {
                at += Vec2::new(next(&mut dice) - 0.5, next(&mut dice) - 0.5) * 500.0;
                [at.x, 0.0, at.y, 2.0 + next(&mut dice) * 9.0]
            });
            (Way::from_line(&row.collect::<Vec<_>>()), if k % 17 == 0 { 420.0 } else { next(&mut dice) * 60.0 })
        };
        (0..150).map(one).collect()
    }
    #[test]
    fn nobody_within_reach_is_missing() {
        let ways = ways();
        let s = Spread::of(ways.iter().enumerate().map(|(i, w)| (i, &w.0, w.1)));
        let (mut dice, mut found, mut named) = (hash(1, 2, 3), 0, 0);
        for _ in 0..20_000 {
            let p = Vec2::new(next(&mut dice) - 0.5, next(&mut dice) - 0.5) * 4200.0;
            let list = s.at(p);
            assert!(list.is_sorted_by(|a, b| a < b));
            for (i, (way, reach)) in ways.iter().enumerate() {
                let near = way.within(p, *reach).is_some();
                assert!(!near || list.contains(&(i as u32)), "way {i} is {reach} wide and missing at {p}");
                found += usize::from(near);
            }
            named += list.len();
        }
        assert!(found > 20_000 && named < found * 3, "{found} within reach, {named} named");
    }
    #[test]
    fn a_way_added_later_keeps_the_order() {
        let ways = ways();
        let all = Spread::of(ways.iter().enumerate().map(|(i, w)| (i, &w.0, w.1)));
        let mut late = Spread::for_reach(420.0);
        for i in (0..ways.len()).rev() {
            late.add(i, &ways[i].0, ways[i].1);
        }
        for k in 0..2000 {
            let p = Vec2::new((k % 50) as f32, (k / 50) as f32) * 80.0 - 2000.0;
            assert_eq!(all.at(p), late.at(p));
        }
    }
}
