use crate::dig::Area;
use glam::{IVec2, Vec2};
use std::collections::{BTreeSet, HashMap};

const CELL: f32 = 0.25;
const SIDE: i32 = 32;
const TILE: f32 = CELL * SIDE as f32;
const BLOCK: i32 = 8;

#[derive(Debug, Default)]
pub struct Paving {
    tiles: HashMap<IVec2, [u32; SIDE as usize]>,
}
impl Paving {
    pub fn add(&mut self, [a, b, c, d]: [Vec2; 4]) {
        self.fill([a, b, c]);
        self.fill([a, c, d]);
    }
    fn fill(&mut self, t: [Vec2; 3]) {
        let t = t.map(|p| p / CELL - 0.5);
        let (low, high) = (t[0].min(t[1]).min(t[2]).y, t[0].max(t[1]).max(t[2]).y);
        for z in low.ceil() as i32..=high.floor() as i32 {
            let (y, mut from, mut to) = (z as f32, f32::MAX, f32::MIN);
            for k in 0..3 {
                let (p, q) = (t[k], t[(k + 1) % 3]);
                if p.y.min(q.y) <= y && y <= p.y.max(q.y) {
                    let x = if p.y == q.y { p.x } else { p.x + (q.x - p.x) * (y - p.y) / (q.y - p.y) };
                    (from, to) = (from.min(x), to.max(x));
                }
            }
            if from <= to {
                self.row(z, from.ceil() as i32, to.floor() as i32);
            }
        }
    }
    fn row(&mut self, z: i32, from: i32, to: i32) {
        let mut x = from;
        while x <= to {
            let tile = x.div_euclid(SIDE);
            let end = to.min(tile * SIDE + SIDE - 1);
            let bits = u32::MAX >> (31 - (end - x)) << x.rem_euclid(SIDE);
            let rows = self.tiles.entry(IVec2::new(tile, z.div_euclid(SIDE))).or_default();
            rows[z.rem_euclid(SIDE) as usize] |= bits;
            x = end + 1;
        }
    }
    pub fn taken(&self, p: Vec2) -> bool {
        let c = (p / CELL).floor().as_ivec2();
        let side = IVec2::splat(SIDE);
        let own = c.rem_euclid(side);
        self.tiles.get(&c.div_euclid(side)).is_some_and(|rows| rows[own.y as usize] >> own.x & 1 != 0)
    }
    pub fn changes(&self, old: &Self) -> Vec<Area> {
        let other = |a: &Self, b: &Self| {
            let new = a.tiles.iter().filter(|(k, rows)| b.tiles.get(*k) != Some(*rows));
            new.map(|(k, _)| (k.x.div_euclid(BLOCK), k.y.div_euclid(BLOCK))).collect::<BTreeSet<_>>()
        };
        let edge = TILE * BLOCK as f32;
        let area = |(x, z): &(i32, i32)| {
            let lo = Vec2::new(*x as f32, *z as f32) * edge;
            (lo, lo + edge)
        };
        other(self, old).union(&other(old, self)).map(area).collect()
    }
    pub fn meets(&self, lo: Vec2, hi: Vec2) -> bool {
        let (a, b) = ((lo / TILE).floor().as_ivec2(), (hi / TILE).floor().as_ivec2());
        (a.y..=b.y).any(|z| (a.x..=b.x).any(|x| self.tiles.contains_key(&IVec2::new(x, z))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Yard;
    #[test]
    fn a_slab_is_taken_to_its_edge_wherever_it_lies() {
        let mut taken = 0;
        for k in 0..24 {
            let turn = Vec2::from_angle(k as f32 * 0.7);
            let slab = |more: f32| Yard {
                mid: Vec2::new(k as f32 * 7.3 - 80.0, 41.0 - k as f32 * 5.9),
                right: turn,
                half: Vec2::new(0.5 + (k % 5) as f32 * 3.0, 6.0) + more,
            };
            let y = slab(0.0);
            let (a, b) = (turn * y.half.x, turn.perp() * y.half.y);
            let mut p = Paving::default();
            p.add([y.mid - a - b, y.mid + a - b, y.mid + a + b, y.mid - a + b]);
            for i in 0..4000 {
                let at = y.mid + Vec2::new((i * 71 % 401) as f32 - 200.0, (i * 113 % 397) as f32 - 198.0) * 0.1;
                let is = p.taken(at);
                assert!(is || slab(-0.18).away(at) > 0.0, "{at} lies on the slab {k}");
                assert!(!is || slab(0.18).away(at) == 0.0, "{at} lies beside the slab {k}");
                assert!(!is || p.meets(at, at));
                taken += is as usize;
            }
        }
        assert!((5000..60_000).contains(&taken), "{taken}");
    }
    #[test]
    fn only_the_blocks_that_differ_are_a_change() {
        let road = |all: &[f32]| {
            let mut p = Paving::default();
            let slab = |x: f32| [[x, 10.0], [x + 9.0, 10.0], [x + 9.0, 20.0], [x, 20.0]].map(Vec2::from);
            all.iter().for_each(|x| p.add(slab(*x)));
            p
        };
        let (a, b) = (road(&[10.0, 90.0]), road(&[10.0, -30.0]));
        let block = |x: f32| (Vec2::new(x, 0.0), Vec2::new(x + 64.0, 64.0));
        assert_eq!(b.changes(&a), [block(-64.0), block(64.0)]);
        assert!(a.changes(&road(&[90.0, 10.0])).is_empty());
        assert_eq!(a.changes(&Paving::default()), Paving::default().changes(&a));
    }
    #[test]
    fn slabs_side_by_side_leave_no_gap() {
        let (mut p, right) = (Paving::default(), Vec2::from_angle(0.4));
        let edge = |k: i32| [right * -4.0, right * 4.0].map(|s| s + right.perp() * k as f32 * 0.97);
        (-40..40).for_each(|k| p.add([edge(k)[0], edge(k)[1], edge(k + 1)[1], edge(k + 1)[0]]));
        for k in 0..7000 {
            let at = right * ((k % 70) as f32 * 0.1 - 3.45) + right.perp() * ((k / 70) as f32 * 0.7 - 35.0);
            assert!(p.taken(at), "{at}");
        }
        assert!(!p.meets(Vec2::splat(60.0), Vec2::splat(90.0)) && !Paving::default().taken(Vec2::ZERO));
    }
}
