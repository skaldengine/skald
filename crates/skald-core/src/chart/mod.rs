mod fog;
mod ink;

pub use fog::fog;

use crate::{
    phys::{Beam, Sight},
    world::{World, is_plant},
};
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use ink::Ink;
use rayon::prelude::*;
use serde::Deserialize;
use skald_render::Sheet;
use std::{collections::BTreeMap, sync::Arc};

pub type Charts = BTreeMap<String, Arc<Sheet>>;

type Color = [f32; 4];

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChartDesc {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub size: u32,
    pub floor: Option<f32>,
    pub cut: f32,
    pub contour: f32,
    pub walls: bool,
    pub land: Color,
    pub high: Color,
    pub water: Color,
    pub road: Color,
    pub wall: Color,
    pub line: Color,
}
impl Default for ChartDesc {
    fn default() -> Self {
        Self {
            from: [-50.0; 2],
            to: [50.0; 2],
            size: 512,
            floor: None,
            cut: 2.2,
            contour: 0.0,
            walls: true,
            land: [0.46, 0.43, 0.35, 1.0],
            high: [0.72, 0.69, 0.60, 1.0],
            water: [0.24, 0.36, 0.42, 1.0],
            road: [0.80, 0.74, 0.60, 1.0],
            wall: [0.17, 0.15, 0.13, 1.0],
            line: [0.20, 0.17, 0.12, 0.45],
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Raster {
    pub from: Vec2,
    pub cell: f32,
    pub wide: usize,
    pub high: usize,
}
impl Raster {
    fn new(d: &ChartDesc) -> Result<Self> {
        let (from, to) = (Vec2::from(d.from), Vec2::from(d.to));
        let span = to - from;
        ensure!(
            from.is_finite() && to.is_finite() && span.min_element() > 0.0,
            "a map needs from = [x, z] and a \
                 larger to = [x, z]"
        );
        ensure!((32..=2048).contains(&d.size), "a map has 32 to 2048 points, not {}", d.size);
        let cell = span.max_element() / d.size as f32;
        let n = (span / cell).round().max(Vec2::ONE).as_uvec2();
        Ok(Self { from, cell, wide: n.x as usize, high: n.y as usize })
    }
    pub fn len(&self) -> usize {
        self.wide * self.high
    }
    pub fn at(&self, i: usize) -> Vec2 {
        self.from + (Vec2::new((i % self.wide) as f32, (i / self.wide) as f32) + 0.5) * self.cell
    }
    pub fn beside(&self, i: usize, dx: isize, dy: isize) -> usize {
        let x = (i % self.wide).saturating_add_signed(dx).min(self.wide - 1);
        let y = (i / self.wide).saturating_add_signed(dy).min(self.high - 1);
        y * self.wide + x
    }
    fn around(&self, p: Vec2, r: f32) -> impl Iterator<Item = usize> + use<> {
        let me = *self;
        let lo = ((p - r - me.from) / me.cell).floor().max(Vec2::ZERO).as_uvec2();
        let hi = ((p + r - me.from) / me.cell).ceil().max(Vec2::ZERO).as_uvec2();
        let (x1, y1) = ((hi.x as usize).min(me.wide), (hi.y as usize).min(me.high));
        let all = (lo.y as usize..y1).flat_map(move |y| (lo.x as usize..x1).map(move |x| y * me.wide + x));
        all.filter(move |i| me.at(*i).distance_squared(p) <= r * r)
    }
}

pub(crate) struct Ground {
    pub height: Vec<f32>,
    pub depth: Vec<f32>,
    pub road: Vec<bool>,
    pub wall: Vec<bool>,
}

pub fn draw(w: &mut World, name: &str, d: &ChartDesc) -> Result<[u32; 2]> {
    ensure!(!w.is_flat(), "a scene with a [canvas] cannot be drawn from above, give the map a picture");
    let r = Raster::new(d)?;
    let g = survey(w, &r, d);
    let px = Ink::new(d, &r, &g).paint();
    let size = [r.wide as u32, r.high as u32];
    w.charts.insert(name.into(), Arc::new(Sheet::picture(size, px)));
    Ok(size)
}
fn survey(w: &World, r: &Raster, d: &ChartDesc) -> Ground {
    let height = heights(w, r, d.floor);
    Ground { depth: depths(w, r, &height), road: roads(w, r), wall: walls(w, r, d, &height), height }
}
fn heights(w: &World, r: &Raster, floor: Option<f32>) -> Vec<f32> {
    let (Some(h), None) = (w.height.as_deref(), floor) else { return vec![floor.unwrap_or(0.0); r.len()] };
    let one = |i: usize| {
        let p = r.at(i);
        let y = if r.cell >= 1.0 { h.wide(p.x, p.y) } else { h.at(p.x, p.y) };
        if y < -1e4 { 0.0 } else { y }
    };
    (0..r.len()).into_par_iter().with_min_len(256).map(one).collect()
}
fn depths(w: &World, r: &Raster, height: &[f32]) -> Vec<f32> {
    let some = !w.water.list.is_empty() || w.scape.as_ref().is_some_and(|s| s.country.waters.any());
    if !some {
        return vec![];
    }
    let mut out = vec![0.0; r.len()];
    for y in (0..r.high).step_by(2) {
        for x in (0..r.wide).step_by(2) {
            let i = y * r.wide + x;
            let p = r.at(i);
            let level = w.wet(Vec3::new(p.x, height[i], p.y)).map(|s| s.y);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let k = r.beside(i, dx, dy);
                out[k] = level.map_or(0.0, |l| (l - height[k]).max(0.0));
            }
        }
    }
    out
}
fn roads(w: &World, r: &Raster) -> Vec<bool> {
    let mut out = vec![false; r.len()];
    let Some(s) = &w.scape else { return out };
    for l in s.country.land.lines.iter().filter(|l| l.river.is_none() && !l.desc.surface.is_empty()) {
        for p in l.way.points() {
            let wide = (p.width * 0.5).max(r.cell * 0.9);
            r.around(Vec2::new(p.pos.x, p.pos.z), wide).for_each(|i| out[i] = true);
        }
    }
    out
}
const LOW: f32 = 0.45;

fn walls(w: &World, r: &Raster, d: &ChartDesc, height: &[f32]) -> Vec<bool> {
    if !d.walls {
        return vec![false; r.len()];
    }
    let beam = |i: usize| {
        let p = r.at(i);
        Beam { from: Vec3::new(p.x, height[i] + d.cut, p.y), dir: Vec3::NEG_Y, max: (d.cut - LOW).max(0.01) }
    };
    let all: Vec<_> = (0..r.len()).map(beam).collect();
    let sight = Sight { loose: false, ..Default::default() };
    w.phys.looks(&all, 0.0, None, &sight).iter().map(|h| h.as_ref().is_some_and(|h| !is_plant(h.entity))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raster() -> Raster {
        Raster::new(&ChartDesc { from: [-10.0, 0.0], to: [10.0, 10.0], size: 40, ..Default::default() }).unwrap()
    }
    #[test]
    fn a_map_keeps_its_shape() {
        let r = raster();
        assert_eq!((r.wide, r.high, r.cell), (40, 20, 0.5));
        assert_eq!((r.at(0), r.at(r.len() - 1)), (Vec2::new(-9.75, 0.25), Vec2::new(9.75, 9.75)));
        assert_eq!((r.beside(0, -1, -1), r.beside(0, 1, 1)), (0, 41));
        let bad = ChartDesc { from: [5.0, 0.0], to: [1.0, 9.0], ..Default::default() };
        assert!(Raster::new(&bad).is_err());
    }
    #[test]
    fn a_road_covers_what_lies_on_it() {
        let r = raster();
        let all: Vec<_> = r.around(Vec2::new(0.0, 5.0), 1.0).collect();
        assert!(all.len() > 8 && all.iter().all(|i| r.at(*i).distance(Vec2::new(0.0, 5.0)) <= 1.0));
        assert_eq!(r.around(Vec2::new(-90.0, 5.0), 1.0).count(), 0);
        assert_eq!(r.around(Vec2::new(90.0, 500.0), 1.0).count(), 0);
    }
}
