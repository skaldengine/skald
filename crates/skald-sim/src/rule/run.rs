//! Ein Programm für einen Block von Zeilen ausführen.
use super::{
    math::{Lane, N, select, select_bits},
    program::{Clock, Op, Program, Reg},
};
use crate::{
    chance::{Dice, noise},
    flow::Flow,
    ground::Ground,
    spots::Spots,
    table::{Data, Id, Table, X, Z},
};
use bytemuck::Zeroable;
use glam::Vec2;

/// Was Formeln lesen dürfen. Während sie laufen, ändert sich davon nichts
pub struct Env<'a> {
    pub tables: &'a [Table],
    pub own: usize,
    pub ground: Ground,
    /// Je Tabelle, wer wo ist. Leer, wo keiner sucht
    pub spots: &'a [Spots],
    pub flows: &'a [Flow],
    pub params: &'a [(String, f32)],
    pub time: Now,
    pub dt: f32,
    pub seed: u64,
}
/// Die Uhr, wie Formeln sie sehen
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub tick: u32,
    pub time: f32,
    pub day: f32,
    pub hour: f32,
    pub year: f32,
}
/// Welche Zeilen in einem Block stehen
#[derive(Clone, Copy)]
pub enum Rows<'a> {
    /// Lückenlos ab hier
    From(usize, usize),
    List(&'a [u32]),
}
impl Rows<'_> {
    pub fn len(&self) -> usize {
        match self {
            Rows::From(_, n) => *n,
            Rows::List(l) => l.len(),
        }
    }
    #[inline]
    pub fn row(&self, k: usize) -> usize {
        match self {
            Rows::From(a, _) => a + k,
            Rows::List(l) => l[k] as usize,
        }
    }
}
/// Register eines Threads
#[derive(Default)]
pub struct Regs(Vec<Lane>);
impl Regs {
    #[inline]
    pub fn get(&self, r: Reg) -> &Lane {
        &self.0[r as usize]
    }
    /// Ziel und Quellen zugleich: Ein Schritt schreibt nie, was er liest, denn jedes Register wird einmal beschrieben
    fn split(&mut self, d: Reg) -> (&[Lane], &mut [Lane]) {
        let (a, b) = self.0.split_at_mut(d as usize);
        (a, b)
    }
}

impl Program {
    pub fn run(&self, e: &Env, rows: Rows, g: &mut Regs) {
        if g.0.len() < self.regs as usize {
            g.0.resize(self.regs as usize, Lane::zeroed());
        }
        for (op, d) in &self.steps {
            let (old, new) = g.split(*d);
            let (now, more) = new.split_first_mut().unwrap();
            step(op, e, rows, old, now, more);
        }
    }
}
fn bits(d: &mut Lane, rows: Rows, f: impl Fn(usize) -> u32) {
    let n = rows.len();
    d.bits_mut()[..n].iter_mut().enumerate().for_each(|(k, v)| *v = f(rows.row(k)));
}
fn nums(d: &mut Lane, rows: Rows, f: impl Fn(usize) -> f32) {
    let n = rows.len();
    d.0[..n].iter_mut().enumerate().for_each(|(k, v)| *v = f(rows.row(k)));
}
/// Eigene Spalte lesen
fn own(d: &mut Lane, rows: Rows, c: &Data) {
    match (c, rows) {
        (Data::F(v), Rows::From(a, n)) => d.0[..n].copy_from_slice(&v[a..a + n]),
        (Data::U(v), Rows::From(a, n)) => d.0[..n].iter_mut().zip(&v[a..a + n]).for_each(|(d, v)| *d = *v as f32),
        (Data::F(v), _) => nums(d, rows, |r| v[r]),
        (Data::U(v), _) => nums(d, rows, |r| v[r] as f32),
    }
}
fn place(t: &Table, row: usize) -> Vec2 {
    Vec2::new(t.f(X)[row], t.f(Z)[row])
}
/// Summe oder Größtes der acht Nachbarn einer Zelle
fn around(g: &Ground, v: &[f32], c: usize, mut f: impl FnMut(f32)) {
    let (i, j) = ((c % g.w) as i32, (c / g.w) as i32);
    for dj in -1..=1 {
        for di in -1..=1 {
            let (x, z) = (i + di, j + dj);
            if (di, dj) != (0, 0) && x >= 0 && z >= 0 && x < g.w as i32 && z < g.h as i32 {
                f(v[z as usize * g.w + x as usize]);
            }
        }
    }
}
/// Richtung, in die eine Schicht steigt, höchstens 1 lang
pub fn slope(g: &Ground, v: &[f32], p: Vec2) -> Vec2 {
    let e = g.cell;
    let at = |dx, dz| g.smooth(v, p + Vec2::new(dx, dz));
    let s = Vec2::new(at(e, 0.0) - at(-e, 0.0), at(0.0, e) - at(0.0, -e));
    // Schon ein schwacher Anstieg gibt eine deutliche Richtung
    s / (s.length() + 0.02)
}

fn step(op: &Op, e: &Env, rows: Rows, old: &[Lane], d: &mut Lane, more: &mut [Lane]) {
    let t = &e.tables[e.own];
    let r = |r: &Reg| &old[*r as usize];
    let n = rows.len();
    let cells = &e.tables[super::CELLS];
    // Wohin ein Bezug führt
    let goes = |who: &Reg, table: usize, k: usize| e.tables[table].at(Id(r(who).bits()[k]));
    match op {
        Op::Num(v) => d.0.fill(*v),
        Op::Param(i) => d.0.fill(e.params[*i].1),
        Op::Clock(c) => d.0.fill(match c {
            Clock::Dt => e.dt,
            Clock::Time => e.time.time,
            Clock::Day => e.time.day,
            Clock::Hour => e.time.hour,
            Clock::Year => e.time.year,
        }),
        Op::Own(c) => own(d, rows, &t.cols[*c].data),
        Op::OwnBits(c) => {
            let v = t.u(*c);
            bits(d, rows, |r| v[r]);
        }
        Op::Me => bits(d, rows, |r| t.id(r).0),
        Op::CellX => nums(d, rows, |r| e.ground.mid(r).x),
        Op::CellZ => nums(d, rows, |r| e.ground.mid(r).y),
        Op::Cell if e.own == super::CELLS => bits(d, rows, |r| r as u32),
        Op::Cell => {
            let (x, z) = (t.f(X), t.f(Z));
            bits(d, rows, |r| e.ground.at(x[r], z[r]) as u32);
        }
        Op::Layer { at, col } => {
            let (at, v) = (r(at).bits(), cells.f(*col));
            (0..n).for_each(|k| d.0[k] = v[at[k] as usize]);
        }
        Op::Around { at, col } => {
            let (at, v) = (r(at).bits(), cells.f(*col));
            for k in 0..n {
                let (mut s, mut m) = (0.0, 0.0);
                around(&e.ground, v, at[k] as usize, |x| (s, m) = (s + x, m + 1.0));
                d.0[k] = if m > 0.0 { s / m } else { 0.0 };
            }
        }
        Op::Highest { at, col } => {
            let (at, v) = (r(at).bits(), cells.f(*col));
            for k in 0..n {
                let mut s = f32::MIN;
                around(&e.ground, v, at[k] as usize, |x| s = s.max(x));
                d.0[k] = s.max(f32::MIN);
            }
        }
        Op::Slope { col, .. } => {
            let v = cells.f(*col);
            for k in 0..n {
                let p = if e.own == super::CELLS { e.ground.mid(rows.row(k)) } else { place(t, rows.row(k)) };
                (d.0[k], more[0].0[k]) = slope(&e.ground, v, p).into();
            }
        }
        Op::Of { who, table, col } => {
            let c = &e.tables[*table].cols[*col];
            (0..n).for_each(|k| d.0[k] = goes(who, *table, k).map_or(0.0, |r| c.get(r)));
        }
        Op::OfBits { who, table, col } => {
            let v = e.tables[*table].u(*col);
            (0..n).for_each(|k| d.bits_mut()[k] = goes(who, *table, k).map_or(0, |r| v[r]));
        }
        Op::Exists { who, table } => (0..n).for_each(|k| d.0[k] = goes(who, *table, k).is_some() as u32 as f32),
        Op::One(f, a) => f.run(d, r(a)),
        Op::Two(f, a, b) => f.run(d, r(a), r(b)),
        Op::Same(a, b) => {
            let (a, b) = (r(a).bits(), r(b).bits());
            (0..N).for_each(|k| d.0[k] = (a[k] == b[k]) as u32 as f32);
        }
        Op::Select(c, a, b) => select(d, r(c), r(a), r(b)),
        Op::SelectBits(c, a, b) => select_bits(d, r(c), r(a), r(b)),
        Op::Rand(salt) => {
            let dice = Dice::new(e.seed, e.time.tick, *salt);
            match rows {
                Rows::From(a, n) => d.0[..n].iter_mut().enumerate().for_each(|(k, v)| *v = dice.f((a + k) as u32)),
                Rows::List(l) => d.0.iter_mut().zip(l).for_each(|(v, r)| *v = dice.f(*r)),
            }
        }
        Op::Noise(x, z, s) => (0..n).for_each(|k| d.0[k] = noise(r(x).0[k], r(z).0[k], r(s).0[k], e.seed)),
        Op::Near { table, r: reach, col } => {
            let (s, reach) = (&e.spots[*table], &r(reach).0);
            let c = col.map(|c| &e.tables[*table].cols[c]);
            for k in 0..n {
                let (row, mut sum) = (rows.row(k), 0.0);
                s.each(place(t, row), reach[k], |o, _, _| {
                    if *table != e.own || o as usize != row {
                        sum += c.map_or(1.0, |c| c.get(o as usize));
                    }
                });
                d.0[k] = sum;
            }
        }
        Op::Nearest { table, r: reach, col } => {
            let (s, reach, to) = (&e.spots[*table], &r(reach).0, &e.tables[*table]);
            let c = col.map(|c| &to.cols[c]);
            for k in 0..n {
                let row = rows.row(k);
                let good =
                    |o: u32| (*table != e.own || o as usize != row) && c.is_none_or(|c| c.get(o as usize) != 0.0);
                let hit = s.nearest(place(t, row), reach[k], good);
                d.bits_mut()[k] = hit.map_or(0, |h| to.id(h.0 as usize).0);
            }
        }
        Op::Total(k) => d.0.fill(e.tables[*k].count() as f32),
        Op::Distance { who, table } => {
            for k in 0..n {
                let far = |o: usize| place(&e.tables[*table], o).distance(place(t, rows.row(k)));
                d.0[k] = goes(who, *table, k).map_or(1e9, far);
            }
        }
        Op::Toward { who, table } => {
            for k in 0..n {
                let way = |o: usize| (place(&e.tables[*table], o) - place(t, rows.row(k))).normalize_or_zero();
                (d.0[k], more[0].0[k]) = goes(who, *table, k).map_or(Vec2::ZERO, way).into();
            }
        }
        Op::Way(g) => {
            for k in 0..n {
                (d.0[k], more[0].0[k]) = e.flows[*g].at(place(t, rows.row(k))).into();
            }
        }
    }
}
