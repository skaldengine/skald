//! Die Straße: eine Mittellinie aus Stationen je Meter und wo ein Punkt der Welt darauf liegt. Höhe und Steigung sind
//! gerechnet, nicht aus Dreiecken, deshalb rollt es sich auch bei 300 km/h glatt.
use super::{
    desc::{From, KerbDesc, PatchDesc, Side, TrackDesc},
    spline::{Spline, ease},
};
use crate::surface::Surfaces;
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug, Default)]
pub struct Station {
    pub p: Vec3,
    /// Richtung in der Ebene und Steigung nach vorn
    pub t: Vec2,
    pub slope: f32,
    /// Krümmung, positiv nach rechts, 1/m
    pub k: f32,
    pub half: f32,
    /// Quergefälle als Tangens, positiv: rechts tiefer
    pub bank: f32,
    /// So weit reicht der eigene Boden neben der Straße, links und rechts
    pub out: [f32; 2],
    /// Nummer des Kerbs + 1
    pub kerb: [u8; 2],
}
/// Kerb und Streifen mit festen Metern
#[derive(Clone, Debug)]
pub struct Kerb {
    pub from: f32,
    pub to: f32,
    pub side: usize,
    pub desc: KerbDesc,
}
#[derive(Clone, Debug)]
pub struct Patch {
    pub from: f32,
    pub to: f32,
    pub side: usize,
    pub width: f32,
    pub gap: f32,
    pub surface: u8,
}
/// Ein Ort auf der Strecke: Meter entlang, Meter quer (rechts positiv)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub s: f32,
    pub t: f32,
}
#[derive(Clone, Debug)]
pub struct Road {
    pub desc: TrackDesc,
    pub list: Vec<Station>,
    pub len: f32,
    /// Abstand der Stationen
    pub step: f32,
    pub kerbs: Vec<Kerb>,
    pub patches: Vec<Patch>,
    /// Start und Ziel in Metern
    pub start: f32,
    pub(super) surfaces: [u8; 4],
    pub(super) grid: super::grid::Grid,
}

impl Road {
    /// `ground` liefert die Höhe des Geländes für Punkte ohne eigene Höhe
    pub fn new(desc: &TrackDesc, all: &Surfaces, ground: &dyn Fn(f32, f32) -> f32) -> Result<Self> {
        let mut knots = desc.knots()?;
        if desc.closed {
            knots.push(knots[0]);
        }
        let mut at = vec![0.0f64];
        for w in knots.windows(2) {
            let d = (w[1].x as f64 - w[0].x as f64).hypot(w[1].z as f64 - w[0].z as f64);
            ensure!(d > 0.05, "points: two points lie on each other at {} {}", w[0].x, w[0].z);
            at.push(at[at.len() - 1] + d);
        }
        let of = |f: &dyn Fn(&super::desc::Knot) -> f32| knots.iter().map(|k| f(k) as f64).collect::<Vec<_>>();
        let line = |v: &[f64]| Spline::new(&at, v, desc.closed);
        let (x, z) = (line(&of(&|k| k.x)), line(&of(&|k| k.z)));
        let y = line(&of(&|k| k.y.unwrap_or_else(|| ground(k.x, k.z))));
        let (width, bank) = (of(&|k| k.width * 0.5), of(&|k| k.bank.to_radians().tan()));
        // Weglänge zu jedem Wert des Parameters, fein aufsummiert
        let end = at[at.len() - 1];
        let n = (end * 8.0).ceil() as usize;
        let mut sum = vec![0.0f64; n + 1];
        for i in 0..n {
            let u = (i as f64 + 0.5) / n as f64 * end;
            sum[i + 1] = sum[i] + x.get(u).1.hypot(z.get(u).1) * end / n as f64;
        }
        let len = sum[n];
        let count = len.round().max(4.0) as usize;
        let step = len / count as f64;
        let total = if desc.closed { count } else { count + 1 };
        let mut list = Vec::with_capacity(total);
        for i in 0..total {
            let s = i as f64 * step;
            let j = sum.partition_point(|v| *v <= s).clamp(1, n);
            let part = (s - sum[j - 1]) / (sum[j] - sum[j - 1]).max(1e-12);
            let u = ((j - 1) as f64 + part) / n as f64 * end;
            let ((px, dx), (pz, dz), (py, dy)) = (x.get(u), z.get(u), y.get(u));
            let l = dx.hypot(dz).max(1e-9);
            list.push(Station {
                p: Vec3::new(px as f32, py as f32, pz as f32),
                t: Vec2::new((dx / l) as f32, (dz / l) as f32),
                slope: (dy / l) as f32,
                half: ease(&at, &width, u) as f32,
                bank: ease(&at, &bank, u) as f32,
                ..Default::default()
            });
        }
        let (len, step) = (len as f32, step as f32);
        let mut start = desc.start;
        if desc.reverse {
            list.reverse();
            for s in &mut list {
                (s.t, s.slope, s.bank) = (-s.t, -s.slope, -s.bank);
            }
            if desc.closed {
                // Die erste Station bleibt die erste
                list.rotate_right(1);
            }
            start = len - start;
        }
        let m = list.len();
        for i in 0..m {
            let (a, b) = if desc.closed { ((i + m - 1) % m, (i + 1) % m) } else { (i.max(1) - 1, (i + 1).min(m - 1)) };
            let (a, b) = (list[a].t, list[b].t);
            list[i].k = a.perp_dot(b).atan2(a.dot(b)) / (2.0 * step);
        }
        let need = |n: &str| all.need(n);
        let surfaces = [need(&desc.surface)?, need(&desc.verge)?, need("kerb")?, need("paint")?];
        let grid = Default::default();
        let (kerbs, patches) = (vec![], vec![]);
        let mut r = Self { desc: desc.clone(), list, len, step, kerbs, patches, start, surfaces, grid };
        r.start = r.wrap(start);
        r.beside(all)?;
        r.grid = super::grid::Grid::new(&r);
        Ok(r)
    }
    /// Kerbs, Streifen und wie breit der eigene Boden ist
    fn beside(&mut self, all: &Surfaces) -> Result<()> {
        let d = self.desc.clone();
        let turn = |from: f32, to: f32, side: Side| {
            if d.reverse { (self.len - to, self.len - from, side.swap()) } else { (from, to, side) }
        };
        let mut kerbs = vec![];
        for k in &d.kerb {
            match k.from {
                From::At(from) => {
                    let (from, to, side) = turn(from, k.to, k.side);
                    let both = (0..2).filter(|s| side.has(*s));
                    kerbs.extend(both.map(|side| Kerb { from, to, side, desc: k.clone() }));
                }
                From::Word(_) => {
                    for (from, to, side) in self.corners() {
                        let l = to - from;
                        let mut add = |from: f32, to: f32, side| kerbs.push(Kerb { from, to, side, desc: k.clone() });
                        // Innen am Scheitel, außen am Ausgang und kurz vor dem Eingang
                        add(from + l * 0.12, to - l * 0.08, side);
                        add(to - (l * 0.3).min(25.0), to + 14.0, 1 - side);
                        add(from - 12.0, from + (l * 0.15).min(12.0), 1 - side);
                    }
                }
            }
        }
        ensure!(kerbs.len() < 255, "a track can have at most 254 kerbs, this one has {}", kerbs.len());
        for p in &d.patch {
            let surface = all.need(&p.surface)?;
            let PatchDesc { width, gap, .. } = *p;
            let (from, to, side) = turn(p.from, p.to, p.side);
            let both = (0..2).filter(|s| side.has(*s));
            self.patches.extend(both.map(|side| Patch { from, to, side, width, gap, surface }));
        }
        let n = self.list.len();
        for i in 0..n {
            let s = i as f32 * self.step;
            for side in 0..2 {
                let k = kerbs.iter().position(|k| k.side == side && self.within(s, k.from, k.to));
                let mut out = d.shoulder.max(0.3) + k.map_or(0.0, |k| kerbs[k].desc.width);
                for p in self.patches.iter().filter(|p| p.side == side && self.within(s, p.from, p.to)) {
                    out = out.max(p.gap + p.width + 1.0);
                }
                self.list[i].kerb[side] = k.map_or(0, |k| k as u8 + 1);
                self.list[i].out[side] = out;
            }
        }
        // Breite nur allmählich ändern: höchstens 0.4 m je Meter
        let most = 0.4 * self.step;
        for side in 0..2 {
            for k in 0..n * 2 {
                let i = k % n;
                let j = if i > 0 {
                    i - 1
                } else if d.closed {
                    n - 1
                } else {
                    0
                };
                self.list[i].out[side] = self.list[i].out[side].max(self.list[j].out[side] - most);
            }
            for k in (0..n * 2).rev() {
                let i = k % n;
                let j = if i + 1 < n {
                    i + 1
                } else if d.closed {
                    0
                } else {
                    n - 1
                };
                self.list[i].out[side] = self.list[i].out[side].max(self.list[j].out[side] - most);
            }
        }
        self.kerbs = kerbs;
        Ok(())
    }
    /// Kurven: (von, bis, Innenseite)
    pub fn corners(&self) -> Vec<(f32, f32, usize)> {
        const TIGHT: f32 = 1.0 / 240.0;
        let (n, mut out) = (self.list.len(), vec![]);
        let sharp = |i: usize| {
            let k = self.list[i % n].k;
            if k > TIGHT {
                1
            } else if k < -TIGHT {
                -1
            } else {
                0
            }
        };
        // Hinter einer Geraden anfangen, damit keine Kurve am Anfang zerschnitten wird
        let first = if self.desc.closed { (0..n).find(|i| sharp(*i) == 0).unwrap_or(0) } else { 0 };
        let mut open: Option<(usize, i32)> = None;
        for i in first..first + n + 1 {
            let k = if i == first + n { 0 } else { sharp(i) };
            if open.is_some_and(|o| o.1 != k) {
                let (a, side) = open.take().unwrap_or_default();
                if (i - a) as f32 * self.step > 14.0 {
                    out.push((a as f32 * self.step, i as f32 * self.step, (side > 0) as usize));
                }
            }
            if open.is_none() && k != 0 {
                open = Some((i, k));
            }
        }
        out
    }
    pub fn wrap(&self, s: f32) -> f32 {
        if self.desc.closed { s.rem_euclid(self.len) } else { s.clamp(0.0, self.len) }
    }
    /// Weg von `a` nach `b`, bei einem Rundkurs der kürzere, rückwärts negativ
    pub fn gap(&self, a: f32, b: f32) -> f32 {
        let d = b - a;
        if self.desc.closed { d - (d / self.len).round() * self.len } else { d }
    }
    pub fn within(&self, s: f32, from: f32, to: f32) -> bool {
        if !self.desc.closed {
            return s >= from && s <= to;
        }
        (s - from).rem_euclid(self.len) <= to - from
    }
    /// Zwei Stationen und der Anteil der zweiten
    pub(super) fn pair(&self, s: f32) -> (&Station, &Station, f32) {
        let n = self.list.len();
        let x = self.wrap(s) / self.step;
        let i = (x as usize).min(n - 1);
        let j = if i + 1 < n {
            i + 1
        } else if self.desc.closed {
            0
        } else {
            i
        };
        (&self.list[i], &self.list[j], (x - i as f32).clamp(0.0, 1.0))
    }
    /// Station an beliebiger Stelle, Lage kubisch
    pub fn at(&self, s: f32) -> Station {
        let (a, b, x) = self.pair(s);
        let (l, y) = (self.step, 1.0 - x);
        let (x2, y2) = (x * x, y * y);
        let (h0, h1) = (y2 * (1.0 + 2.0 * x), x2 * (3.0 - 2.0 * x));
        let (g0, g1) = (x * y2 * l, -x2 * y * l);
        let p = Vec3::new(
            h0 * a.p.x + h1 * b.p.x + g0 * a.t.x + g1 * b.t.x,
            h0 * a.p.y + h1 * b.p.y + g0 * a.slope + g1 * b.slope,
            h0 * a.p.z + h1 * b.p.z + g0 * a.t.y + g1 * b.t.y,
        );
        let mix = |p: f32, q: f32| p + (q - p) * x;
        Station {
            p,
            t: a.t.lerp(b.t, x).normalize_or(a.t),
            slope: mix(a.slope, b.slope),
            k: mix(a.k, b.k),
            half: mix(a.half, b.half),
            bank: mix(a.bank, b.bank),
            out: [mix(a.out[0], b.out[0]), mix(a.out[1], b.out[1])],
            kerb: a.kerb,
        }
    }
}
impl Station {
    pub fn right(&self) -> Vec2 {
        Vec2::new(-self.t.y, self.t.x)
    }
}
