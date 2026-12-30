use crate::{
    WaterDesc,
    water::{COLS, GRID, WRow},
};
use glam::Vec3;

const ROWS: usize = 16;
const GROUP: usize = 64;
const SPACING: f32 = 0.2;
const RAPID: f32 = 0.2;
const NEAR: f32 = 60.0;
const FLAT: f32 = 400.0;
const ACROSS: u32 = 5;
const LONG: usize = 8;

#[derive(Clone, Copy, Debug)]
struct Part {
    mid: Vec3,
    half: Vec3,
    rapid: bool,
    width: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub first: u32,
    pub step: [u32; 2],
    pub squares: [u32; 2],
}
pub struct Sight {
    parts: Vec<Part>,
    groups: Vec<Part>,
    rows: usize,
    far: f32,
}
impl Piece {
    fn end(&self) -> u32 {
        self.first + self.squares[1] * self.step[1]
    }
}
impl Part {
    fn around(points: impl Iterator<Item = Vec3>, more: Vec3) -> Self {
        let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        Self { mid: (lo + hi) * 0.5, half: (hi - lo) * 0.5 + more, rapid: false, width: 0.0 }
    }
    fn is_in(&self, planes: &[[f32; 4]]) -> bool {
        planes.iter().all(|p| {
            let n = Vec3::new(p[0], p[1], p[2]);
            n.dot(self.mid) + n.abs().dot(self.half) + p[3] >= 0.0
        })
    }
    fn away(&self, eye: Vec3) -> f32 {
        ((eye - self.mid).abs() - self.half).max(Vec3::ZERO).length()
    }
    fn step(&self, away: f32) -> [u32; 2] {
        let away = if self.rapid { away * 0.25 } else { away };
        let across = if away >= FLAT { ACROSS } else { 1 };
        let wide = if self.rapid { 0.0 } else { self.width / (COLS - 1) as f32 / SPACING };
        let along = (away / NEAR * 2.0).max(wide).clamp(1.0, ROWS as f32);
        [across, 1 << (along as u32).ilog2()]
    }
}
impl Sight {
    pub fn new(d: &WaterDesc, rows: &[WRow]) -> Self {
        let more = Vec3::splat(1.0 + d.waves.max(0.0));
        if rows.is_empty() {
            let half = Vec3::new(d.size[0], 0.0, d.size[1]) * 0.5 + more;
            let lake = vec![Part { mid: d.pos, half, rapid: false, width: 0.0 }];
            return Self { groups: lake.clone(), parts: lake, rows: 0, far: d.far };
        }
        let one = |r: usize| {
            let rows = &rows[r..(r + ROWS + 1).min(rows.len())];
            let points = rows.iter().flat_map(|r| [0, COLS / 2, COLS - 1].map(|c| Vec3::from(r.vert(c).pos)));
            let rapid = rows.iter().any(|r| r.steep > RAPID);
            let width = rows.iter().fold(f32::MAX, |m, r| m.min(r.width));
            Part { rapid, width, ..Part::around(points, more) }
        };
        let parts: Vec<Part> = (0..rows.len().saturating_sub(1).max(1)).step_by(ROWS).map(one).collect();
        let ends = |p: &Part| [p.mid - p.half, p.mid + p.half];
        let groups = parts.chunks(GROUP).map(|c| Part::around(c.iter().flat_map(ends), Vec3::ZERO)).collect();
        Self { parts, groups, rows: rows.len(), far: d.far }
    }
    pub fn boxes(&self, p: &Piece) -> impl Iterator<Item = [Vec3; 2]> {
        let (from, to) = (p.first as usize / ROWS, (p.end() as usize).div_ceil(ROWS));
        let own = if self.is_river() { from..to.min(self.parts.len()) } else { 0..self.parts.len() };
        self.parts[own].iter().map(|p| [p.mid, p.half])
    }
    pub fn is_river(&self) -> bool {
        self.rows > 0
    }
    fn reaches(&self, p: &Part, eye: Vec3) -> bool {
        self.far <= 0.0 || p.away(eye) <= self.far
    }
    pub fn is_beyond(&self, eye: Vec3) -> bool {
        !self.groups.iter().any(|g| self.reaches(g, eye))
    }
    fn near(&self, eye: Vec3, planes: &[[f32; 4]]) -> impl Iterator<Item = usize> {
        let shown = move |p: &Part| p.is_in(planes) && self.reaches(p, eye);
        let groups = self.groups.iter().enumerate().filter(move |g| shown(g.1));
        groups
            .flat_map(move |(g, _)| g * GROUP..((g + 1) * GROUP).min(self.parts.len()))
            .filter(move |k| shown(&self.parts[*k]))
    }
    pub fn seen(&self, eye: Vec3, planes: &[[f32; 4]]) -> bool {
        self.near(eye, planes).next().is_some()
    }
    pub fn pieces(&self, eye: Vec3, planes: Option<&[[f32; 4]]>) -> Vec<Piece> {
        if !self.is_river() {
            let whole = Piece { first: 0, step: [1; 2], squares: [GRID - 1; 2] };
            return self.near(eye, planes.unwrap_or_default()).map(|_| whole).collect();
        }
        let mut out: Vec<Piece> = vec![];
        for k in self.near(eye, planes.unwrap_or_default()) {
            let step = self.parts[k].step(self.parts[k].away(eye));
            let first = (k * ROWS) as u32;
            let along = (ROWS.min(self.rows - 1 - k * ROWS) as u32).div_ceil(step[1]);
            match out.last_mut() {
                Some(p) if p.step == step && p.end() == first && first - p.first < (LONG * ROWS) as u32 => {
                    p.squares[1] += along
                }
                _ => out.push(Piece { first, step, squares: [(COLS - 1) as u32 / step[0], along] }),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
