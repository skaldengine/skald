use super::{Body, Space};
use crate::see::find::stand::probes;
use glam::Vec3;
use std::collections::HashMap;

pub const REACH: f32 = 60.0;
const LIFT: f32 = 0.5;
const CLOSE: f32 = 0.02;
const SAMPLES: usize = 200;

pub struct Thing {
    pub ids: Vec<u32>,
    pub pos: Vec3,
}

pub fn drops(s: &Space, things: &[Thing]) -> Vec<Option<f32>> {
    let own: Vec<Own> = things.iter().map(|t| Own::of(s, t)).collect();
    let mut order: Vec<usize> = (0..own.len()).collect();
    order.sort_by(|a, b| own[*a].lo.y.total_cmp(&own[*b].lo.y));
    let (mut out, mut moved) = (vec![None; own.len()], HashMap::new());
    for i in order {
        out[i] = own[i].drop(s, &moved);
        let down = out[i].unwrap_or(0.0);
        moved.extend(own[i].bodies.iter().map(|b| (b.id, down)));
    }
    out
}

struct Own<'s> {
    bodies: Vec<&'s Body>,
    lo: Vec3,
    hi: Vec3,
}
impl<'s> Own<'s> {
    fn of(s: &'s Space, t: &Thing) -> Self {
        let bodies: Vec<&Body> = t.ids.iter().filter_map(|id| Some(&s.bodies[s.body(*id)?])).collect();
        let around = |(lo, hi): (Vec3, Vec3), b: &&Body| (lo.min(b.lo), hi.max(b.hi));
        let (lo, hi) = match &bodies[..] {
            [] => (t.pos, t.pos),
            [first, rest @ ..] => rest.iter().fold((first.lo, first.hi), around),
        };
        Self { bodies, lo, hi }
    }
    fn points(&self) -> Vec<Vec3> {
        if self.bodies.is_empty() { vec![self.lo] } else { self.bodies.iter().flat_map(|b| probes(b)).collect() }
    }
    fn holds(&self, b: &Body) -> bool {
        let within = |k: usize| b.lo[k] >= self.lo[k] - CLOSE && b.hi[k] <= self.hi[k] + CLOSE;
        b.lo.y >= self.lo.y - CLOSE && within(0) && within(2)
    }
    fn is_above(&self, p: Vec3) -> bool {
        p.y <= self.hi.y && [0, 2].iter().all(|k| (self.lo[*k]..=self.hi[*k]).contains(&p[*k]))
    }
    fn drop(&self, s: &Space, moved: &HashMap<u32, f32>) -> Option<f32> {
        let below: Vec<(&Body, f32)> = s
            .near(self.lo - Vec3::Y * REACH, self.hi)
            .into_iter()
            .map(|i| &s.bodies[i])
            .filter(|b| !b.shape.cards && !self.holds(b))
            .map(|b| (b, moved.get(&b.id).copied().unwrap_or(0.0)))
            .collect();
        let mut least: Option<f32> = None;
        let mut count = |gap: f32| least = Some(least.map_or(gap, |l| l.min(gap)));
        for p in self.points() {
            let foot = p.y <= self.lo.y + CLOSE;
            let up = (if foot { LIFT } else { CLOSE }).min(self.hi.y + CLOSE - p.y);
            for (b, by) in &below {
                if let Some((dist, _)) = b.ray(p + Vec3::Y * up, Vec3::NEG_Y, REACH + up) {
                    count(dist - up + by);
                }
            }
            if let Some(soil) = s.soil(p).filter(|soil| *soil < self.hi.y + LIFT && p.y - soil < REACH) {
                count(p.y - soil);
            }
        }
        for (b, by) in &below {
            for q in b.samples(SAMPLES).into_iter().map(|q| q.0).filter(|q| self.is_above(*q)) {
                if let Some(gap) = self.gap_above(q) {
                    count(gap + by);
                }
            }
        }
        least
    }
    fn gap_above(&self, q: Vec3) -> Option<f32> {
        let first = |from: Vec3, way: Vec3, max: f32| {
            self.bodies.iter().filter_map(|b| Some(b.ray(from, way, max)?.0)).min_by(f32::total_cmp)
        };
        if self.bodies.iter().any(|b| b.holds(q)) {
            return first(q, Vec3::NEG_Y, LIFT).map(|deep| -deep);
        }
        first(q - Vec3::Y * CLOSE, Vec3::Y, REACH).map(|dist| dist - CLOSE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::see::space::shape::tests::cube;
    use glam::Mat4;
    use std::sync::Arc;

    fn block(id: u32, pos: Vec3, size: Vec3) -> Body {
        let m = Mat4::from_translation(pos + Vec3::Y * size.y / 2.0) * Mat4::from_scale(size);
        Body::new(id, Arc::new(cube(0.5)), m)
    }
    fn down(bodies: Vec<Body>, things: &[&[u32]]) -> Vec<Option<f32>> {
        let things: Vec<Thing> = things.iter().map(|ids| Thing { ids: ids.to_vec(), pos: Vec3::ZERO }).collect();
        let all = drops(&Space::of(bodies, None), &things);
        all.into_iter().map(|d| d.map(|d| (d * 1e3).round() / 1e3 + 0.0)).collect()
    }
    fn floor() -> Body {
        block(1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0))
    }
    fn at(x: f32, y: f32) -> Vec3 {
        Vec3::new(x, y, 0.0)
    }

    #[test]
    fn what_floats_comes_down_and_what_sank_comes_up() {
        let all = || vec![floor(), block(2, at(0.0, 2.0), Vec3::ONE), block(3, at(5.0, -0.3), Vec3::ONE)];
        assert_eq!(down(all(), &[&[2], &[3]]), [Some(2.0), Some(-0.3)]);
        assert_eq!(down(vec![block(2, at(0.0, 2.0), Vec3::ONE)], &[&[2]]), [None]);
    }
    #[test]
    fn a_pile_comes_down_together_in_any_order() {
        let all = vec![floor(), block(2, at(0.0, 2.0), Vec3::ONE), block(3, at(0.2, 5.0), Vec3::ONE)];
        assert_eq!(down(all, &[&[3], &[2]]), [Some(4.0), Some(2.0)]);
    }
    #[test]
    fn a_board_lies_on_posts_that_none_of_its_corners_meet() {
        let post = |id: u32, x: f32| block(id, at(x, 0.0), Vec3::new(0.2, 1.0, 0.2));
        let board = block(4, at(0.0, 3.0), Vec3::new(6.0, 0.1, 2.0));
        assert_eq!(down(vec![floor(), post(2, -1.3), post(3, 1.3), board], &[&[4]]), [Some(2.0)]);
    }
    #[test]
    fn a_chair_stays_under_its_table_and_a_house_on_its_floor() {
        let part = |id: u32, x: f32, y: f32, size: [f32; 3]| block(id, at(x, y), size.into());
        let table = part(2, 1.0, 0.7, [2.0, 0.05, 1.0]);
        let (seat, back) = (part(3, 0.2, 0.0, [0.5, 0.45, 0.5]), part(4, -0.1, 0.0, [0.06, 0.9, 0.5]));
        assert_eq!(down(vec![floor(), table, seat, back], &[&[3, 4]]), [Some(0.0)]);
        let (walls, roof) = (part(5, -3.0, 0.0, [0.2, 3.0, 6.0]), part(6, 0.0, 3.0, [6.2, 0.2, 6.0]));
        let crate_inside = part(7, 1.0, 0.0, [0.4, 0.4, 0.4]);
        assert_eq!(down(vec![floor(), walls, roof, crate_inside], &[&[5, 6]]), [Some(0.0)]);
    }
    #[test]
    fn a_thing_without_a_model_goes_down_with_its_origin() {
        let things = [Thing { ids: vec![9], pos: at(1.0, 2.5) }];
        let all = drops(&Space::of(vec![floor()], None), &things);
        assert!((all[0].unwrap() - 2.5).abs() < 1e-4);
    }
}
