mod area;
mod cells;
mod taken;
#[cfg(test)]
mod tests;

use super::{Rng, Surface, random::noise};
use crate::Height;
use area::Areas;
use glam::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};
use skald_drive::track::Road;
use std::{collections::HashMap, f32::consts::TAU};
use taken::Taken;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ScatterDesc {
    pub models: Vec<String>,
    pub count: u32,
    pub seed: u64,
    pub center: Vec2,
    pub on: Vec<String>,
    pub along: Vec<Vec2>,
    pub areas: Vec<Vec<Vec2>>,
    pub row: f32,
    pub margin: f32,
    pub road: [f32; 2],
    pub verge: [f32; 2],
    pub radius: [f32; 2],
    pub scale: [f32; 2],
    pub sink: f32,
    pub align: f32,
    pub tilt: f32,
    pub avoid: Vec<[f32; 3]>,
    pub path: Vec<Vec2>,
    pub paths: Vec<Vec<Vec2>>,
    pub height: [f32; 2],
    pub path_width: f32,
    pub spacing: f32,
    pub clump: f32,
    pub max_slope: f32,
    pub snow: f32,
    pub wind: bool,
    pub collide: f32,
    pub rt: bool,
    pub rt_detail: f32,
    pub far: f32,
}
impl Default for ScatterDesc {
    fn default() -> Self {
        Self {
            models: vec![],
            count: 0,
            seed: 1,
            center: Vec2::ZERO,
            on: vec![],
            along: vec![],
            areas: vec![],
            row: 0.0,
            margin: 0.0,
            road: [0.0; 2],
            verge: [0.0; 2],
            radius: [0.0, 10.0],
            scale: [0.8, 1.2],
            sink: 0.0,
            align: 0.5,
            tilt: 5.0,
            avoid: vec![],
            path: vec![],
            paths: vec![],
            height: [-1e9, 1e9],
            path_width: 0.0,
            spacing: 0.0,
            clump: 0.0,
            max_slope: 90.0,
            snow: -1.0,
            wind: false,
            collide: 0.0,
            rt: true,
            rt_detail: 1.0,
            far: 0.0,
        }
    }
}

pub struct Placed {
    pub model: usize,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    pub variation: f32,
}
struct Spot {
    p: Vec2,
    on: Option<(f32, Vec3)>,
}
enum Draw {
    Spot(Spot),
    Miss,
    Never,
}
struct Band<'a> {
    line: &'a [Vec2],
    run: Vec<f32>,
}
struct Grid {
    size: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl ScatterDesc {
    pub fn place(&self, h: Option<&Height>, on: Option<&Surface>, road: Option<&Road>) -> Vec<Placed> {
        let mut r = Rng(self.seed.wrapping_mul(0x5851F42D4C957F2D));
        let mut out: Vec<Placed> = vec![];
        if self.models.is_empty() {
            return out;
        }
        let band = Band::new(&self.along);
        let areas = Areas::new(&self.areas, self.row, self.margin);
        let taken = Taken::new(self);
        let mut grid = Grid::new(self.spacing * self.scale[0].max(self.scale[1]));
        let other = on.is_some() || self.verge[1] > 0.0 || self.road[1] > 0.0 || self.along.len() > 1;
        let other = other && !self.areas.is_empty();
        let mut tries = 0;
        while (out.len() as u32) < self.count && tries < self.count * 30 {
            tries += 1;
            let spot = match self.draw(&mut r, on, (&band, &areas), road) {
                Draw::Spot(s) => s,
                Draw::Miss => continue,
                Draw::Never => break,
            };
            let dice: [f32; 6] = std::array::from_fn(|_| r.f());
            let scale = self.scale[0] + (self.scale[1] - self.scale[0]) * dice[1] * dice[1];
            let verge = self.verge[1] > 0.0;
            if other && !areas.holds(spot.p) {
                continue;
            }
            if !verge && road.is_some_and(|r| r.outside(spot.p.x, spot.p.y) < self.road[0].max(0.2)) {
                continue;
            }
            if taken.holds(spot.p)
                || self.is_clearing(spot.p)
                || (self.spacing > 0.0 && grid.crowded(&out, spot.p, scale, self.spacing))
            {
                continue;
            }
            let Some((y, n)) = self.stand(h, &spot) else { continue };
            if self.spacing > 0.0 {
                grid.add(spot.p, out.len() as u32);
            }
            out.push(self.settle(Vec3::new(spot.p.x, y, spot.p.y), n, scale, dice));
        }
        out
    }
    fn draw(&self, r: &mut Rng, on: Option<&Surface>, (band, areas): (&Band, &Areas), road: Option<&Road>) -> Draw {
        let ring = self.radius[0]..=self.radius[1];
        let (a, u) = (r.f() * TAU, r.f());
        if let Some(s) = on {
            let Some((q, n)) = s.pick(r) else { return Draw::Never };
            if self.center != Vec2::ZERO && !ring.contains(&q.xz().distance(self.center)) {
                return Draw::Miss;
            }
            return Draw::Spot(Spot { p: q.xz(), on: Some((q.y, n)) });
        }
        if self.verge[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            let at = road.bank(a / TAU, u * 2.0 - 1.0, self.verge);
            return at.map_or(Draw::Miss, |(p, on)| Draw::Spot(Spot { p, on }));
        }
        if self.road[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            let p = road.verge(a / TAU, u * 2.0 - 1.0, self.road[1]);
            return if road.outside(p.x, p.y) <= self.road[1] { Draw::Spot(Spot { p, on: None }) } else { Draw::Miss };
        }
        if self.along.len() > 1 {
            let p = band.pick(r, self.radius[1]);
            return if ring.contains(&to_line(&self.along, p)) { Draw::Spot(Spot { p, on: None }) } else { Draw::Miss };
        }
        if !self.areas.is_empty() {
            return areas.pick(r).map_or(Draw::Miss, |p| Draw::Spot(Spot { p, on: None }));
        }
        let rad = (self.radius[0].powi(2) * (1.0 - u) + self.radius[1].powi(2) * u).sqrt();
        Draw::Spot(Spot { p: self.center + Vec2::new(a.cos(), a.sin()) * rad, on: None })
    }
    fn is_clearing(&self, p: Vec2) -> bool {
        self.clump > 0.0 && noise(p.x * 0.45, p.y * 0.45, self.seed) < self.clump * 0.62
    }
    fn stand(&self, h: Option<&Height>, spot: &Spot) -> Option<(f32, Vec3)> {
        let p = spot.p;
        let ground = h.map_or((0.0, Vec3::Y), |h| (h.at(p.x, p.y), h.normal(p.x, p.y)));
        let (y, n) = spot.on.unwrap_or(ground);
        if spot.on.is_some() && h.is_some_and(|h| h.covers(p.x, p.y)) && y < ground.0 {
            return None;
        }
        let flat = n.y >= self.max_slope.to_radians().cos();
        (flat && (self.height[0]..=self.height[1]).contains(&y)).then_some((y, n))
    }
    fn settle(&self, p: Vec3, n: Vec3, scale: f32, [pick, _, yaw, tx, tz, variation]: [f32; 6]) -> Placed {
        let lean = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, self.align).normalize());
        let t = self.tilt.to_radians();
        let turn = Quat::from_euler(EulerRot::YXZ, yaw * TAU, (tx - 0.5) * 2.0 * t, (tz - 0.5) * 2.0 * t);
        Placed {
            model: ((pick * self.models.len() as f32) as usize).min(self.models.len() - 1),
            pos: Vec3::new(p.x, p.y - self.sink * scale, p.z),
            rot: lean * turn,
            scale,
            variation,
        }
    }
}
impl<'a> Band<'a> {
    fn new(line: &'a [Vec2]) -> Self {
        let mut run = vec![0.0];
        for w in line.windows(2) {
            run.push(run[run.len() - 1] + w[0].distance(w[1]));
        }
        Self { line, run }
    }
    fn pick(&self, r: &mut Rng, wide: f32) -> Vec2 {
        let run = &self.run;
        let x = r.f() * run[run.len() - 1];
        let k = run.partition_point(|l| *l < x).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[k - 1], self.line[k]);
        let side = (b - a).normalize_or(Vec2::X).perp();
        a.lerp(b, (x - run[k - 1]) / (run[k] - run[k - 1]).max(1e-6)) + side * (r.f() * 2.0 - 1.0) * wide
    }
}
impl Grid {
    fn new(size: f32) -> Self {
        Self { size: size.max(0.01), cells: HashMap::new() }
    }
    fn cell(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.size).floor() as i32, (p.y / self.size).floor() as i32)
    }
    fn add(&mut self, p: Vec2, nr: u32) {
        self.cells.entry(self.cell(p)).or_default().push(nr);
    }
    fn crowded(&self, all: &[Placed], p: Vec2, scale: f32, spacing: f32) -> bool {
        let g = self.cell(p);
        let close = |q: &u32| {
            let q = &all[*q as usize];
            q.pos.xz().distance(p) < spacing * 0.5 * (scale + q.scale)
        };
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (g.0 + i, g.1 + j)));
        near.filter_map(|c| self.cells.get(&c)).any(|c| c.iter().any(close))
    }
}
fn to_line(line: &[Vec2], p: Vec2) -> f32 {
    line.windows(2).map(|w| to_piece(w[0], w[1], p)).fold(f32::MAX, f32::min)
}
fn to_piece(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let (ab, ap) = (b - a, p - a);
    (ap - ab * (ap.dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0)).length()
}
#[cfg(test)]
thread_local! {
    static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn asked() {
    #[cfg(test)]
    ASKED.with(|a| a.set(a.get() + 1));
}
