mod ahead;
mod area;
mod cells;
mod grid;
mod taken;
#[cfg(test)]
mod tests;

use super::{Rng, Surface, random::noise};
use crate::Height;
use ahead::ahead;
use area::Areas;
use glam::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};
use grid::Grid;
use serde::{Deserialize, Serialize};
use skald_drive::track::Road;
use std::f32::consts::TAU;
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
    beside: Option<f32>,
}
struct Plant {
    p: Vec2,
    ground: (f32, Vec3),
    scale: f32,
    dice: [f32; 6],
}
enum Try {
    Plant(Plant),
    Miss,
    Never,
}
struct By<'a> {
    height: Option<&'a Height>,
    on: Option<&'a Surface>,
    road: Option<&'a Road>,
    band: Band<'a>,
    areas: Areas<'a>,
    taken: Taken,
    other: bool,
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

impl ScatterDesc {
    pub fn place(&self, h: Option<&Height>, on: Option<&Surface>, road: Option<&Road>) -> Vec<Placed> {
        let mut r = Rng(self.seed.wrapping_mul(0x5851F42D4C957F2D));
        let mut out: Vec<Placed> = vec![];
        if self.models.is_empty() {
            return out;
        }
        let other = on.is_some() || self.verge[1] > 0.0 || self.road[1] > 0.0 || self.along.len() > 1;
        let by = By {
            height: h,
            on,
            road,
            band: Band::new(&self.along),
            areas: Areas::new(&self.areas, self.row, self.margin),
            taken: Taken::new(self),
            other: other && !self.areas.is_empty(),
        };
        let mut grid = Grid::new(self.spacing * self.scale[0].max(self.scale[1]));
        let (mut tries, most) = (0, self.count * 30);
        while (out.len() as u32) < self.count && tries < most {
            let wanted = self.wanted(out.len() as u32, tries);
            let all = ahead(&mut r, wanted, |r| self.attempt(r, &by, &grid, &out));
            for t in all {
                if out.len() as u32 >= self.count || tries >= most {
                    break;
                }
                tries += 1;
                let Plant { p, ground: (y, n), scale, dice } = match t {
                    Try::Plant(p) => p,
                    Try::Miss => continue,
                    Try::Never => return out,
                };
                if self.spacing > 0.0 {
                    if grid.crowded(&out, p, scale, self.spacing) {
                        continue;
                    }
                    grid.add(p, out.len() as u32);
                }
                out.push(self.settle(Vec3::new(p.x, y, p.y), n, scale, dice));
            }
        }
        out
    }
    fn wanted(&self, found: u32, tries: u32) -> u32 {
        let each = if tries > 0 { tries as f32 / found.max(1) as f32 } else { 1.0 };
        ((self.count - found) as f32 * each * 1.2).min((self.count * 30 - tries) as f32).ceil() as u32
    }
    fn attempt(&self, r: &mut Rng, by: &By, grid: &Grid, out: &[Placed]) -> Try {
        let spot = match self.draw(r, by.on, (&by.band, &by.areas), by.road) {
            Draw::Spot(s) => s,
            Draw::Miss => return Try::Miss,
            Draw::Never => return Try::Never,
        };
        let dice: [f32; 6] = std::array::from_fn(|_| r.f());
        let scale = self.scale[0] + (self.scale[1] - self.scale[0]) * dice[1] * dice[1];
        let p = spot.p;
        if by.other && !by.areas.holds(p) {
            return Try::Miss;
        }
        let beside = |r: &Road| spot.beside.unwrap_or_else(|| r.outside(p.x, p.y));
        if self.verge[1] <= 0.0 && by.road.is_some_and(|r| beside(r) < self.road[0].max(0.2)) {
            return Try::Miss;
        }
        if by.taken.holds(p) || self.is_clearing(p) || (self.spacing > 0.0 && grid.crowded(out, p, scale, self.spacing))
        {
            return Try::Miss;
        }
        self.stand(by.height, &spot).map_or(Try::Miss, |ground| Try::Plant(Plant { p, ground, scale, dice }))
    }
    fn draw(&self, r: &mut Rng, on: Option<&Surface>, (band, areas): (&Band, &Areas), road: Option<&Road>) -> Draw {
        let ring = self.radius[0]..=self.radius[1];
        let at = |p: Vec2| Spot { p, on: None, beside: None };
        let (a, u) = (r.f() * TAU, r.f());
        if let Some(s) = on {
            let Some((q, n)) = s.pick(r) else { return Draw::Never };
            if self.center != Vec2::ZERO && !ring.contains(&q.xz().distance(self.center)) {
                return Draw::Miss;
            }
            return Draw::Spot(Spot { p: q.xz(), on: Some((q.y, n)), beside: None });
        }
        if self.verge[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            let at = road.bank(a / TAU, u * 2.0 - 1.0, self.verge);
            return at.map_or(Draw::Miss, |(p, on)| Draw::Spot(Spot { p, on, beside: None }));
        }
        if self.road[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            let p = road.verge(a / TAU, u * 2.0 - 1.0, self.road[1]);
            let past = road.outside(p.x, p.y);
            return if past <= self.road[1] { Draw::Spot(Spot { beside: Some(past), ..at(p) }) } else { Draw::Miss };
        }
        if self.along.len() > 1 {
            let p = band.pick(r, self.radius[1]);
            return if ring.contains(&to_line(&self.along, p)) { Draw::Spot(at(p)) } else { Draw::Miss };
        }
        if !self.areas.is_empty() {
            return areas.pick(r).map_or(Draw::Miss, |p| Draw::Spot(at(p)));
        }
        let rad = (self.radius[0].powi(2) * (1.0 - u) + self.radius[1].powi(2) * u).sqrt();
        Draw::Spot(at(self.center + Vec2::new(a.cos(), a.sin()) * rad))
    }
    fn is_clearing(&self, p: Vec2) -> bool {
        self.clump > 0.0 && noise(p.x * 0.45, p.y * 0.45, self.seed) < self.clump * 0.62
    }
    fn stand(&self, h: Option<&Height>, spot: &Spot) -> Option<(f32, Vec3)> {
        let p = spot.p;
        let under = |y: f32| h.is_some_and(|h| h.covers(p.x, p.y) && y < h.at(p.x, p.y));
        let (y, n) = match (spot.on, h) {
            (Some((y, _)), _) if under(y) => return None,
            (Some(on), _) => on,
            (None, Some(h)) => (h.at(p.x, p.y), h.normal(p.x, p.y)),
            (None, None) => (0.0, Vec3::Y),
        };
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
