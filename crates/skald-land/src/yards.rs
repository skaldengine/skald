use crate::dig::Area;
use glam::{IVec2, Vec2};
use std::collections::{HashMap, HashSet};

const CELL: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yard {
    pub mid: Vec2,
    pub right: Vec2,
    pub half: Vec2,
}
impl Yard {
    fn key(&self) -> [u32; 6] {
        let (m, r, h) = (self.mid, self.right, self.half);
        [m.x, m.y, r.x, r.y, h.x, h.y].map(f32::to_bits)
    }
    pub fn away(&self, p: Vec2) -> f32 {
        let d = p - self.mid;
        let own = Vec2::new(d.dot(self.right), d.dot(self.right.perp()));
        (own.abs() - self.half).max(Vec2::ZERO).length()
    }
    pub fn area(&self) -> Area {
        let reach = self.right.abs() * self.half.x + self.right.perp().abs() * self.half.y;
        (self.mid - reach, self.mid + reach)
    }
}

#[derive(Debug, Default)]
pub struct Yards {
    all: Vec<Yard>,
    cells: HashMap<IVec2, Vec<u32>>,
}
fn cells(lo: Vec2, hi: Vec2) -> impl Iterator<Item = IVec2> {
    let (a, b) = ((lo / CELL).floor().as_ivec2(), (hi / CELL).floor().as_ivec2());
    (a.y..=b.y).flat_map(move |z| (a.x..=b.x).map(move |x| IVec2::new(x, z)))
}
impl Yards {
    pub fn new(all: Vec<Yard>) -> Self {
        let mut own: HashMap<IVec2, Vec<u32>> = HashMap::new();
        for (k, y) in all.iter().enumerate() {
            let (lo, hi) = y.area();
            cells(lo, hi).for_each(|c| own.entry(c).or_default().push(k as u32));
        }
        Self { all, cells: own }
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    pub fn free(&self, p: Vec2, reach: f32) -> bool {
        let taken =
            |c: IVec2| self.cells.get(&c).is_some_and(|c| c.iter().any(|k| self.all[*k as usize].away(p) < reach));
        self.is_empty() || !cells(p - reach, p + reach).any(taken)
    }
    pub fn changes(&self, old: &Self) -> Vec<Area> {
        let keys = |y: &Self| y.all.iter().map(Yard::key).collect::<HashSet<_>>();
        let (new, was) = (keys(self), keys(old));
        let come = self.all.iter().filter(|y| !was.contains(&y.key()));
        come.chain(old.all.iter().filter(|y| !new.contains(&y.key()))).map(Yard::area).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn yard(x: f32, z: f32, half: Vec2) -> Yard {
        Yard { mid: Vec2::new(x, z), right: Vec2::Y, half }
    }
    #[test]
    fn a_yard_knows_its_walls() {
        let y = yard(10.0, 0.0, Vec2::new(5.0, 2.0));
        assert_eq!(y.away(Vec2::new(11.0, 4.0)), 0.0);
        assert!((y.away(Vec2::new(10.0, 8.0)) - 3.0).abs() < 1e-5 && (y.away(Vec2::new(14.0, 0.0)) - 2.0).abs() < 1e-5);
        assert_eq!(y.area(), (Vec2::new(8.0, -5.0), Vec2::new(12.0, 5.0)));
    }
    #[test]
    fn the_grid_says_the_same_as_every_yard_alone() {
        let turn = |k: i32| Vec2::from_angle(k as f32 * 0.7);
        let one = |k: i32| Yard {
            mid: Vec2::new((k * 37 % 200 - 100) as f32, (k * 53 % 190 - 95) as f32),
            right: turn(k),
            half: Vec2::new(2.0 + (k % 7) as f32 * 9.0, 1.0 + (k % 3) as f32),
        };
        let all: Vec<Yard> = (0..40).map(one).collect();
        let grid = Yards::new(all.clone());
        let mut taken = 0;
        for k in 0..4000 {
            let p = Vec2::new((k * 71 % 2601) as f32 - 1300.0, (k * 113 % 2503) as f32 - 1250.0) * 0.1;
            let reach = 0.3 + (k % 40) as f32;
            let free = all.iter().all(|y| y.away(p) >= reach);
            assert_eq!(grid.free(p, reach), free, "{p} with {reach}");
            taken += u32::from(!free);
        }
        assert!((400..3600).contains(&taken), "{taken}");
    }
    #[test]
    fn only_what_came_or_went_is_a_change() {
        let y = |x: f32| yard(x, 0.0, Vec2::ONE);
        let (a, b) = (Yards::new(vec![y(0.0), y(50.0)]), Yards::new(vec![y(50.0), y(90.0)]));
        assert_eq!(b.changes(&a), [y(90.0).area(), y(0.0).area()]);
        assert!(a.changes(&Yards::new(vec![y(50.0), y(0.0)])).is_empty());
    }
}
