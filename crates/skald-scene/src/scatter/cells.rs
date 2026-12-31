use glam::{USizeVec2, Vec2};

pub(super) type Reach = (Vec2, Vec2);

const MOST: usize = 256;

pub(super) struct Cells {
    lo: Vec2,
    size: Vec2,
    side: usize,
    lists: Vec<Vec<u32>>,
    wide: Vec<u32>,
}
pub(super) fn padded(lo: Vec2, hi: Vec2, reach: f32) -> Reach {
    let far = lo.abs().max(hi.abs()).max_element() + reach;
    let reach = reach + far * 1e-5 + 1e-3;
    (lo - reach, hi + reach)
}
impl Cells {
    pub fn new(all: &[Reach]) -> Self {
        let sound = |r: &Reach| r.0.is_finite() && r.1.is_finite();
        let whole = all.iter().filter(|r| sound(r)).fold((Vec2::MAX, Vec2::MIN), |w, r| (w.0.min(r.0), w.1.max(r.1)));
        let side = ((all.len() as f32).sqrt() * 4.0).clamp(1.0, MOST as f32) as usize;
        let size = ((whole.1 - whole.0) / side as f32).max(Vec2::splat(1e-3));
        let mut cells = Self { lo: whole.0, size, side, lists: vec![vec![]; side * side], wide: vec![] };
        for (k, r) in all.iter().enumerate() {
            let (a, b) = (cells.cell(r.0), cells.cell(r.1));
            if !sound(r) || (b.x - a.x + 1) * (b.y - a.y + 1) > MOST {
                cells.wide.push(k as u32);
                continue;
            }
            for y in a.y..=b.y {
                cells.lists[y * side + a.x..=y * side + b.x].iter_mut().for_each(|l| l.push(k as u32));
            }
        }
        cells
    }
    fn cell(&self, p: Vec2) -> USizeVec2 {
        ((p - self.lo) / self.size).as_usizevec2().min(USizeVec2::splat(self.side - 1))
    }
    pub fn at(&self, p: Vec2) -> impl Iterator<Item = usize> + '_ {
        let c = self.cell(p);
        self.wide.iter().chain(&self.lists[c.y * self.side + c.x]).map(|k| *k as usize)
    }
    #[cfg(test)]
    pub fn corners(&self) -> Vec<Vec2> {
        let at = |x: usize, y: usize| self.lo + self.size * Vec2::new(x as f32, y as f32);
        (0..=self.side).flat_map(|k| [at(k, k), at(k, self.side - k), at(k, self.side / 2)]).collect()
    }
}
