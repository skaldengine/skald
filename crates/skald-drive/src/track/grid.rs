use super::road::{Place, Road};
use glam::{Vec2, Vec3};

const CELL: f32 = 12.0;
const EACH: usize = 4;
const APART: f32 = 45.0;
const LAYERS: usize = 3;

#[derive(Clone, Debug, Default)]
pub struct Grid {
    low: Vec2,
    size: [usize; 2],
    from: Vec<u32>,
    list: Vec<u16>,
}
impl Grid {
    pub fn new(r: &Road) -> Self {
        let reach = |s: &super::road::Station| s.half + s.out[0].max(s.out[1]) + r.desc.blend + EACH as f32 * r.step;
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for s in &r.list {
            let p = Vec2::new(s.p.x, s.p.z);
            low = low.min(p - reach(s));
            high = high.max(p + reach(s));
        }
        let size = ((high - low) / CELL).ceil().max(Vec2::ONE);
        let size = [size.x as usize, size.y as usize];
        let mut cells = vec![vec![]; size[0] * size[1]];
        for (i, s) in r.list.iter().enumerate().step_by(EACH) {
            let (p, far) = (Vec2::new(s.p.x, s.p.z) - low, reach(s));
            let a = ((p - far) / CELL).max(Vec2::ZERO);
            let b = (p + far) / CELL;
            for y in a.y as usize..=(b.y as usize).min(size[1] - 1) {
                for x in a.x as usize..=(b.x as usize).min(size[0] - 1) {
                    let near =
                        p.clamp(Vec2::new(x as f32, y as f32) * CELL, Vec2::new(x as f32 + 1.0, y as f32 + 1.0) * CELL);
                    if near.distance(p) <= far {
                        cells[y * size[0] + x].push((i / EACH) as u16);
                    }
                }
            }
        }
        let mut from = vec![0];
        for c in &cells {
            from.push(from[from.len() - 1] + c.len() as u32);
        }
        Self { low, size, from, list: cells.concat() }
    }
    fn near(&self, x: f32, z: f32) -> &[u16] {
        let p = (Vec2::new(x, z) - self.low) / CELL;
        if p.x < 0.0 || p.y < 0.0 || p.x >= self.size[0] as f32 || p.y >= self.size[1] as f32 {
            return &[];
        }
        let i = p.y as usize * self.size[0] + p.x as usize;
        &self.list[self.from[i] as usize..self.from[i + 1] as usize]
    }
}
impl Road {
    fn drop(&self, p: Vec2, mut s: f32) -> Place {
        let near = EACH as f32 * self.step;
        let (mut low, mut high) = (s - near * 1.5, s + near * 1.5);
        for _ in 0..12 {
            let (at, t, k) = self.foot(s);
            let d = p - at;
            let ahead = d.dot(t);
            if ahead > 0.0 {
                low = s
            } else {
                high = s
            }
            let mut next = s + ahead / (1.0 - k * d.dot(Vec2::new(-t.y, t.x))).max(0.25);
            if !(low..=high).contains(&next) {
                next = (low + high) * 0.5;
            }
            let go = next - s;
            s = next;
            if go.abs() < 1e-4 {
                break;
            }
        }
        let s = self.wrap(s);
        let c = self.at(s);
        Place { s, t: (p - Vec2::new(c.p.x, c.p.z)).dot(c.right()) }
    }
    pub fn place_near(&self, p: Vec3, s: f32) -> Option<Place> {
        let at = self.drop(Vec2::new(p.x, p.z), s);
        let open = self.desc.closed || (at.s > 0.0 && at.s < self.len);
        if open && self.gap(s, at.s).abs() < EACH as f32 * self.step { Some(at) } else { self.place(p) }
    }
    pub fn place(&self, p: Vec3) -> Option<Place> {
        let q = Vec2::new(p.x, p.z);
        let far = |i: u16| {
            let s = &self.list[i as usize * EACH];
            let high = ((s.p.y - p.y).abs() - 3.0).max(0.0);
            Vec2::new(s.p.x, s.p.z).distance_squared(q) + high * high * 40.0
        };
        let best = self.grid.near(p.x, p.z).iter().min_by(|a, b| far(**a).total_cmp(&far(**b)))?;
        let at = self.drop(q, *best as f32 * EACH as f32 * self.step);
        if !self.desc.closed && (at.s <= 0.0 || at.s >= self.len) {
            let c = self.at(at.s);
            if (q - Vec2::new(c.p.x, c.p.z)).dot(c.t).abs() > 0.05 {
                return None;
            }
        }
        Some(at)
    }
    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        let q = Vec2::new(x, z);
        let near = EACH as f32 * self.step;
        let mut left = [f32::NAN; LAYERS];
        let mut top: Option<f32> = None;
        for n in 0..LAYERS {
            let next = |i: &u16| {
                let (at, s) = (*i as f32 * near, &self.list[*i as usize * EACH]);
                let far = Vec2::new(s.p.x, s.p.z).distance_squared(q);
                let wide = s.half + s.out[0].max(s.out[1]) + near * 1.5;
                let new = far <= wide * wide && left[..n].iter().all(|o| self.gap(*o, at).abs() > APART);
                new.then_some((far, at))
            };
            let all = self.grid.near(x, z).iter().filter_map(next);
            let Some((_, s)) = all.min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
            left[n] = s;
            let at = self.drop(q, s);
            let c = self.at(at.s);
            let past = (q - Vec2::new(c.p.x, c.p.z)).dot(c.t).abs() > 0.05;
            if !past && at.t.abs() <= c.half + c.out[(at.t > 0.0) as usize] {
                let y = self.cut(&c, at.s, at.t).y;
                top = Some(top.map_or(y, |t| t.max(y)));
            }
        }
        top
    }
    pub(super) fn places(&self, x: f32, z: f32) -> Vec<Place> {
        let q = Vec2::new(x, z);
        let far = |i: u16| {
            let s = &self.list[i as usize * EACH];
            Vec2::new(s.p.x, s.p.z).distance_squared(q)
        };
        let mut near = self.grid.near(x, z).to_vec();
        near.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
        let mut out: Vec<Place> = vec![];
        for i in near {
            let s = i as f32 * EACH as f32 * self.step;
            if out.iter().all(|o| self.gap(o.s, s).abs() > APART) {
                let at = self.drop(q, s);
                let c = self.at(at.s);
                if out.is_empty() || (q - Vec2::new(c.p.x, c.p.z)).dot(c.t).abs() < 0.3 {
                    out.push(at);
                }
            }
            if out.len() == LAYERS {
                break;
            }
        }
        out
    }
}
