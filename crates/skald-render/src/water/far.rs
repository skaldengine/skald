use super::course::Run;
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::collections::HashMap;

const CELL: f32 = 64.0;
const EVERY: usize = 5;
const JOINED: f32 = 3.0;
pub(super) const RIM: f32 = 3.0;
pub(super) const FALLS: f32 = 0.6;

#[derive(Debug)]
struct Spot {
    p: Vec3,
    reach: f32,
    dir: Vec2,
    flow: f32,
    who: u32,
}
#[derive(Default, Debug)]
pub(super) struct Far {
    spots: Vec<Spot>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}
fn cell(p: Vec2) -> (i32, i32) {
    let c = (p / CELL).floor();
    (c.x as i32, c.y as i32)
}
impl Far {
    pub fn add(&mut self, who: usize, run: &[Run], flow: f32, (lo, hi): (Vec2, Vec2)) {
        let last = run.len().saturating_sub(1);
        for q in run.iter().enumerate().filter(|(i, _)| i % EVERY == 0 || *i == last).map(|q| q.1) {
            let (at, reach) = (q.p.xz(), q.w * 0.5 + RIM);
            let known = (at - reach).cmpge(lo).all() && (at + reach).cmple(hi).all();
            if known || q.steep >= FALLS {
                continue;
            }
            let (a, b, nr) = (cell(at - reach), cell(at + reach), self.spots.len() as u32);
            for z in a.1..=b.1 {
                (a.0..=b.0).for_each(|x| self.cells.entry((x, z)).or_default().push(nr));
            }
            self.spots.push(Spot { p: q.p, reach, dir: q.dir, flow, who: who as u32 });
        }
    }
    pub fn at(&self, p: Vec2) -> Option<(usize, Vec3)> {
        let away = |i: &usize| self.spots[*i].p.xz().distance(p);
        let list = self.cells.get(&cell(p))?.iter().map(|i| *i as usize);
        let i = list.filter(|i| away(i) < self.spots[*i].reach).min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let s = &self.spots[i];
        let along = (p - s.p.xz()).dot(s.dir);
        let next = if along > 0.0 { Some(i + 1) } else { i.checked_sub(1) };
        let next = next.and_then(|k| self.spots.get(k)).filter(|o| o.who == s.who);
        let y = next.map_or(s.p.y, |o| {
            let gap = o.p.xz().distance(s.p.xz());
            if gap > JOINED { s.p.y } else { s.p.y + (o.p.y - s.p.y) * (along.abs() / gap.max(0.01)).min(0.5) }
        });
        Some((s.who as usize, Vec3::new(s.dir.x * s.flow, y, s.dir.y * s.flow)))
    }
}

#[cfg(test)]
mod tests {
    use crate::water::{WaterDesc, WaterSet};
    use glam::Vec2;

    fn river(path: Vec<[f32; 4]>, flow: f32) -> WaterDesc {
        WaterDesc { path, flow, ..Default::default() }
    }
    #[test]
    fn a_river_has_a_level_on_its_whole_length() {
        let line = |z: f32| (0..=80).map(|k| [k as f32 * 100.0 - 4000.0, 80.0 - k as f32, z, 8.0]).collect();
        let set = WaterSet::new(&[river(line(-3000.0), 1.0), river(line(3000.0), 2.0)]);
        for k in 0..779 {
            let x = k as f32 * 10.0 - 3890.0;
            for (nr, z) in [-3000.0, 3000.0].into_iter().enumerate() {
                let (who, v) = set.river(Vec2::new(x, z + 2.0)).unwrap();
                assert!(who == nr && (v.y - (40.0 - x / 100.0)).abs() < 0.03, "{who} {v} at {x}");
                assert!((v.x - (nr + 1) as f32).abs() < 1e-3 && v.z.abs() < 1e-3);
                assert_eq!(set.at(x, z + 2.0), Some(v));
            }
            assert!(set.river(Vec2::new(x, 2990.0)).is_none() && set.at(x, 500.0).is_none());
        }
        assert!(set.at(4100.0, 3000.0).is_none());
    }
    #[test]
    fn the_level_has_no_steps_where_a_long_river_is_looked_up() {
        let set = WaterSet::new(&[river(vec![[-3000.0, 200.0, 0.0, 10.0], [3000.0, 0.0, 0.0, 10.0]], 1.0)]);
        let y = |x: f32| set.at(x, 1.0).unwrap().y;
        let most = (0..20_000).map(|k| 1000.0 + k as f32 * 0.05).map(|x| (y(x + 0.05) - y(x)).abs());
        assert!(most.fold(0.0, f32::max) < 0.01);
    }
    #[test]
    fn more_than_256_rivers_keep_their_numbers() {
        let one = |k: usize| river(vec![[0.0, 1.0, k as f32 * 30.0, 4.0], [20.0, 0.0, k as f32 * 30.0, 4.0]], 1.0);
        let set = WaterSet::new(&(0..300).map(one).collect::<Vec<_>>());
        for k in [0, 149, 254, 255, 256, 299] {
            assert_eq!(set.river(Vec2::new(10.0, k as f32 * 30.0)).unwrap().0, k);
        }
        let near = |k: usize| river(vec![[0.0, 1.0, k as f32 * 3.0, 1.0], [20.0, 0.0, k as f32 * 3.0, 1.0]], 1.0);
        let set = WaterSet::new(&(0..300).map(near).collect::<Vec<_>>());
        assert_eq!(set.river(Vec2::new(10.0, 290.0 * 3.0)).unwrap().0, 290);
    }
}
