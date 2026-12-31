use super::{
    Rng, asked,
    cells::{Cells, padded},
};
use glam::Vec2;

struct Area<'a> {
    line: &'a [Vec2],
    rows: Rows,
    dir: Vec2,
    low: Vec2,
    size: Vec2,
}
pub(super) struct Areas<'a> {
    all: Vec<Area<'a>>,
    sum: Vec<f32>,
    row: f32,
    margin: f32,
    near: Cells,
}
struct Rows {
    lo: f32,
    size: f32,
    lists: Vec<Vec<u32>>,
}

impl<'a> Area<'a> {
    fn new(line: &'a [Vec2]) -> Option<Self> {
        if line.len() < 3 {
            return None;
        }
        let long = edges(line).max_by(|a, b| a.0.distance(a.1).total_cmp(&b.0.distance(b.1)))?;
        let dir = (long.1 - long.0).normalize_or(Vec2::X);
        let flat = |p: &Vec2| Vec2::new(p.dot(dir), p.dot(dir.perp()));
        let low = line.iter().map(flat).fold(Vec2::MAX, Vec2::min);
        let high = line.iter().map(flat).fold(Vec2::MIN, Vec2::max);
        Some(Self { line, rows: Rows::new(line), dir, low, size: high - low })
    }
    fn round(&self) -> f32 {
        edges(self.line).map(|(a, b)| a.distance(b)).sum()
    }
    fn spot(&self, [s, t]: [f32; 2], row: f32) -> Vec2 {
        let mut q = self.size * Vec2::new(s, t);
        if row > 0.0 {
            let count = (self.size.y / row + 0.01).floor().max(1.0);
            let free = (self.size.y - (count - 1.0) * row) * 0.5;
            q.y = free + (t * count).floor().min(count - 1.0) * row;
        }
        let q = self.low + q;
        self.dir * q.x + self.dir.perp() * q.y
    }
    fn rim(&self, [s, t]: [f32; 2], margin: f32) -> Vec2 {
        let mut left = s * self.round();
        for (a, b) in edges(self.line) {
            let long = a.distance(b);
            if left <= long && long > 0.0 {
                let side = (b - a).perp() / long;
                let p = a + (b - a) * (left / long);
                let q = p + side * t * margin;
                return if self.inside(q) { q } else { p - side * t * margin };
            }
            left -= long;
        }
        self.line[0]
    }
    fn inside(&self, p: Vec2) -> bool {
        let over = |k: &&u32| {
            asked();
            let k = **k as usize;
            crosses(self.line[k], self.line[(k + 1) % self.line.len()], p)
        };
        self.rows.at(p.y).iter().filter(over).count() % 2 == 1
    }
}
impl<'a> Areas<'a> {
    pub fn new(all: &'a [Vec<Vec2>], row: f32, margin: f32) -> Self {
        let all: Vec<_> = all.iter().filter_map(|l| Area::new(l)).collect();
        let mut sum = 0.0;
        let part = |a: &Area| {
            sum += if margin > 0.0 { a.round() } else { a.size.x * a.size.y };
            sum
        };
        let sum = all.iter().map(part).collect();
        let reach = |a: &Area| {
            let ends = a.line.iter().fold((Vec2::MAX, Vec2::MIN), |e, p| (e.0.min(*p), e.1.max(*p)));
            let sound = a.line.iter().all(|p| p.is_finite());
            if sound { padded(ends.0, ends.1, 0.0) } else { (Vec2::NAN, Vec2::NAN) }
        };
        let near = Cells::new(&all.iter().map(reach).collect::<Vec<_>>());
        Self { all, sum, row, margin, near }
    }
    pub fn holds(&self, p: Vec2) -> bool {
        self.near.at(p).any(|k| self.all[k].inside(p))
    }
    #[cfg(test)]
    pub fn corners(&self) -> Vec<Vec2> {
        let mut all = self.near.corners();
        for a in &self.all {
            let ends = (0..=a.rows.lists.len()).map(|k| a.rows.lo + a.rows.size * k as f32);
            all.extend(ends.flat_map(|y| [Vec2::new(a.line[0].x, y), Vec2::new(a.line[0].x - 20.0, y)]));
        }
        all
    }
    pub fn pick(&self, r: &mut Rng) -> Option<Vec2> {
        let dice = [r.f(), r.f()];
        let x = r.f() * self.sum.last()?;
        let a = &self.all[self.sum.partition_point(|s| *s < x).min(self.all.len() - 1)];
        let p = if self.margin > 0.0 { a.rim(dice, self.margin) } else { a.spot(dice, self.row) };
        a.inside(p).then_some(p)
    }
}
fn edges(line: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..line.len()).map(move |i| (line[i], line[(i + 1) % line.len()]))
}
fn crosses(a: Vec2, b: Vec2, p: Vec2) -> bool {
    (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
}
impl Rows {
    fn new(line: &[Vec2]) -> Self {
        let sound = line.iter().all(|p| p.is_finite());
        let ends = line.iter().fold((f32::MAX, f32::MIN), |e, p| (e.0.min(p.y), e.1.max(p.y)));
        let count = if sound { (line.len() / 4).clamp(1, 256) } else { 1 };
        let size = ((ends.1 - ends.0) / count as f32).max(1e-3);
        let mut rows = Self { lo: ends.0, size, lists: vec![vec![]; count] };
        for (k, (a, b)) in edges(line).enumerate() {
            let (from, to) = (rows.row(a.y.min(b.y)), rows.row(a.y.max(b.y)));
            rows.lists[from..=to].iter_mut().for_each(|l| l.push(k as u32));
        }
        rows
    }
    fn row(&self, y: f32) -> usize {
        (((y - self.lo) / self.size) as usize).min(self.lists.len() - 1)
    }
    fn at(&self, y: f32) -> &[u32] {
        &self.lists[self.row(y)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScatterDesc;

    fn strip() -> Vec<Vec2> {
        let d = Vec2::new(0.8, 0.6);
        let at = |x: f32, y: f32| Vec2::new(100.0, -50.0) + d * x + d.perp() * y;
        vec![at(0.0, 0.0), at(40.0, 0.0), at(40.0, 6.0), at(0.0, 6.0)]
    }
    fn plants(row: f32, margin: f32) -> Vec<Vec2> {
        let d = ScatterDesc {
            models: vec!["a".into()],
            count: 400,
            areas: vec![strip()],
            row,
            margin,
            ..Default::default()
        };
        let all = d.place(None, None, None);
        assert_eq!(all.len(), 400);
        let back = |p: Vec2| {
            let (q, d) = (p - Vec2::new(100.0, -50.0), Vec2::new(0.8, 0.6));
            Vec2::new(q.dot(d), q.dot(d.perp()))
        };
        all.iter().map(|p| back(Vec2::new(p.pos.x, p.pos.z))).collect()
    }
    #[test]
    fn stays_inside() {
        for q in plants(0.0, 0.0) {
            assert!(q.x > -0.01 && q.x < 40.01 && q.y > -0.01 && q.y < 6.01, "{q}");
        }
    }
    #[test]
    fn stands_in_rows() {
        let all = plants(1.0, 0.0);
        assert!(all.iter().all(|q| ((q.y - 0.5) - (q.y - 0.5).round()).abs() < 0.01));
        assert_eq!((0..6).filter(|k| all.iter().any(|q| (q.y - 0.5 - *k as f32).abs() < 0.1)).count(), 6);
    }
    #[test]
    fn stands_at_the_edge() {
        for q in plants(0.0, 0.5) {
            let edge = q.x.min(40.0 - q.x).min(q.y).min(6.0 - q.y);
            assert!((-0.01..0.51).contains(&edge), "{q}");
        }
    }
}
