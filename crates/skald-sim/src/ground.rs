//! Der Boden: ein Raster aus Zellen über der Fläche der Simulation, dazu Höhe, Steilheit und Wasser.
use crate::table::{Column, Table, Type};
use glam::Vec2;
use rayon::prelude::*;

/// Was die Welt über den Boden weiß. Die Simulation fragt nur beim Aufbau
pub trait Land: Sync {
    fn height(&self, x: f32, z: f32) -> f32;
    /// Höhe des Wasserspiegels, `None` = keins
    fn water(&self, _x: f32, _z: f32) -> Option<f32> {
        None
    }
}
/// Eben und trocken
pub struct Flat;
impl Land for Flat {
    fn height(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Ecke mit den kleinsten Werten
    pub from: Vec2,
    pub cell: f32,
    pub w: usize,
    pub h: usize,
}
/// Feste Spalten der Zellen
pub const HEIGHT: usize = 0;
pub const STEEP: usize = 1;
/// Tiefe des Wassers in Metern
pub const WATER: usize = 2;
/// 1 = begehbar
pub const WALK: usize = 3;
pub const LAYERS: usize = 4;

impl Ground {
    pub fn new(area: [f32; 4], cell: f32) -> Self {
        let from = Vec2::new(area[0].min(area[2]), area[1].min(area[3]));
        let size = Vec2::new((area[2] - area[0]).abs(), (area[3] - area[1]).abs());
        let n = |v: f32| ((v / cell).ceil() as usize).clamp(1, 4096);
        Self { from, cell, w: n(size.x), h: n(size.y) }
    }
    /// So viele Zellen hat keiner mehr
    pub(crate) const MOST: usize = 4096 * 4096;
    pub fn cells(&self) -> usize {
        self.w * self.h
    }
    /// Zelle von hier, die unter der Zelle `c` eines anderen Bodens liegt
    pub(crate) fn under(&self, other: &Self, c: usize) -> Option<usize> {
        let p = other.mid(c);
        if self == other { Some(c) } else { self.inside(p).then(|| self.at(p.x, p.y)) }
    }
    pub fn to(&self) -> Vec2 {
        self.from + Vec2::new(self.w as f32, self.h as f32) * self.cell
    }
    /// Zelle unter der Stelle, am Rand die nächste
    #[inline]
    pub fn at(&self, x: f32, z: f32) -> usize {
        let i = (((x - self.from.x) / self.cell) as i32).clamp(0, self.w as i32 - 1);
        let j = (((z - self.from.y) / self.cell) as i32).clamp(0, self.h as i32 - 1);
        j as usize * self.w + i as usize
    }
    #[inline]
    pub fn inside(&self, p: Vec2) -> bool {
        p.cmpge(self.from).all() && p.cmplt(self.to()).all()
    }
    #[inline]
    pub fn mid(&self, i: usize) -> Vec2 {
        self.from + (Vec2::new((i % self.w) as f32, (i / self.w) as f32) + 0.5) * self.cell
    }
    /// Tabelle der Zellen mit Höhe, Steilheit und Wasser. `steep`: so steil geht noch jemand
    pub fn table(&self, land: &dyn Land, steep: f32) -> Table {
        let mut t = Table::bare("cells");
        for n in ["height", "steepness", "water", "walkable"] {
            t.add(Column::new(n, Type::Number).fixed());
        }
        t.fill(self.cells());
        let e = self.cell * 0.5;
        let one = |i: usize| {
            let p = self.mid(i);
            let y = |dx: f32, dz: f32| land.height(p.x + dx, p.y + dz);
            let (mid, sx, sz) = (y(0.0, 0.0), y(e, 0.0) - y(-e, 0.0), y(0.0, e) - y(0.0, -e));
            let slope = crate::exact::atan2(Vec2::new(sx, sz).length(), self.cell).to_degrees();
            let deep = land.water(p.x, p.y).map_or(0.0, |w| (w - mid).max(0.0));
            [mid, slope, deep, (slope <= steep && deep < 0.6) as u32 as f32]
        };
        let all: Vec<[f32; 4]> = (0..self.cells()).into_par_iter().with_min_len(256).map(one).collect();
        for c in 0..4 {
            t.f_mut(c).iter_mut().zip(&all).for_each(|(v, a)| *v = a[c]);
        }
        t
    }
    /// Zwischen den Mitten der Zellen gemittelt, damit nichts springt
    pub fn smooth(&self, v: &[f32], p: Vec2) -> f32 {
        let q = (p - self.from) / self.cell - 0.5;
        let (i, j) = (q.x.floor(), q.y.floor());
        let (u, w) = (q.x - i, q.y - j);
        let at = |di: i32, dj: i32| {
            let x = (i as i32 + di).clamp(0, self.w as i32 - 1) as usize;
            v[(j as i32 + dj).clamp(0, self.h as i32 - 1) as usize * self.w + x]
        };
        let row = |dj| at(0, dj) + (at(1, dj) - at(0, dj)) * u;
        row(0) + (row(1) - row(0)) * w
    }
    /// Alle Zellen, deren Mitte in diesem Umkreis liegt
    pub fn within(&self, p: Vec2, r: f32) -> impl Iterator<Item = (usize, f32)> + '_ {
        let k = |v: f32, n: usize| (v / self.cell).clamp(0.0, n as f32 - 1.0) as usize;
        let (a, b) = (p - r - self.from, p + r - self.from);
        let (i0, i1, j0, j1) = (k(a.x, self.w), k(b.x, self.w), k(a.y, self.h), k(b.y, self.h));
        (j0..=j1).flat_map(move |j| (i0..=i1).map(move |i| j * self.w + i)).filter_map(move |c| {
            let d = self.mid(c).distance(p);
            (d <= r).then_some((c, d))
        })
    }
}
