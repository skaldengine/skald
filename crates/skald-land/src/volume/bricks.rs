use glam::{IVec3, Vec3};
use std::collections::{BTreeSet, HashMap, HashSet};

const BITS: usize = 2;
pub(super) const SIDE: usize = 5;
pub(super) const CELLS: usize = 64;

type Key = [i32; 3];

pub(super) struct Space {
    pub origin: Vec3,
    pub step: f32,
    levels: Vec<BTreeSet<Key>>,
}
pub(super) struct Bricks {
    pub all: Vec<(usize, IVec3)>,
    at: HashMap<(usize, Key), usize>,
    levels: usize,
}
impl Space {
    pub fn new(origin: Vec3, step: f32, levels: usize) -> Self {
        Self { origin, step, levels: vec![BTreeSet::new(); levels] }
    }
    pub fn at(&self, p: IVec3) -> Vec3 {
        self.origin + p.as_vec3() * self.step
    }
    pub fn want(&mut self, level: usize, lo: Vec3, hi: Vec3) {
        let key = |p: Vec3| {
            let q = ((p - self.origin) / self.step).floor().as_ivec3();
            q.to_array().map(|v| v >> (level + BITS))
        };
        let (a, b) = (key(lo), key(hi));
        for z in a[2]..=b[2] {
            for y in a[1]..=b[1] {
                self.levels[level].extend((a[0]..=b[0]).map(|x| [x, y, z]));
            }
        }
    }
    pub fn bricks(&self) -> Bricks {
        let mut levels = self.levels.clone();
        for l in (1..levels.len()).rev() {
            let mut finer: HashSet<Key> = HashSet::new();
            for (m, keys) in levels[..l].iter().enumerate() {
                finer.extend(keys.iter().map(|k| k.map(|v| v >> (l - m))));
            }
            let (split, whole): (BTreeSet<Key>, BTreeSet<Key>) = levels[l].iter().partition(|k| finer.contains(*k));
            levels[l] = whole;
            for k in split {
                let child = |c: usize| std::array::from_fn(|a| k[a] * 2 + (c >> a & 1) as i32);
                levels[l - 1].extend((0..8).map(child));
            }
        }
        let count = levels.len();
        let keys: Vec<(usize, Key)> =
            levels.into_iter().enumerate().flat_map(|(l, all)| all.into_iter().map(move |k| (l, k))).collect();
        let all = keys.iter().map(|(l, k)| (*l, IVec3::from_array(k.map(|v| v << (l + BITS))))).collect();
        Bricks { all, at: keys.into_iter().enumerate().map(|(i, k)| (k, i)).collect(), levels: count }
    }
}
impl Bricks {
    pub fn find(&self, p: IVec3) -> Option<(usize, usize)> {
        let p = p.to_array();
        (0..self.levels).find_map(|l| {
            let brick = self.at.get(&(l, p.map(|v| v >> (l + BITS))))?;
            let [x, y, z] = p.map(|v| (v >> l & 3) as usize);
            Some((l, brick * CELLS + (z * 4 + y) * 4 + x))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fine_cells_take_the_place_of_coarse_ones() {
        let mut s = Space::new(Vec3::ZERO, 1.0, 3);
        s.want(2, Vec3::splat(-20.0), Vec3::splat(20.0));
        s.want(0, Vec3::splat(1.0), Vec3::splat(2.0));
        let b = s.bricks();
        assert_eq!(b.find(IVec3::splat(1)).unwrap().0, 0);
        assert_eq!(b.find(IVec3::splat(9)).unwrap().0, 1);
        assert_eq!(b.find(IVec3::splat(-1)).unwrap().0, 2);
        assert!(b.find(IVec3::splat(40)).is_none());
        let room: i64 = b.all.iter().map(|(l, _)| 64i64 << (3 * l)).sum();
        assert_eq!(room, 64 * 64 * 64, "every place belongs to one cell");
    }
}
