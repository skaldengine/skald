//! Eine Straße sucht sich ihren Weg: am Hang entlang, in Kehren hinauf, um Seen herum. A* auf einem groben Raster. Zum
//! Zustand gehört die Richtung: So kostet eine Kurve etwas, und keine ist enger als eine Kehre. Und wie hoch die Straße
//! über oder unter dem Boden liegt: In der Kehre darf sie kurz zurückbleiben, einen Berg hinauf nicht.
use glam::Vec2;
use rayon::prelude::*;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Züge wie beim Springer im Schach, der Reihe nach im Kreis: 16 Richtungen
const MOVES: [(i32, i32); 16] = [
    (1, 0),
    (2, 1),
    (1, 1),
    (1, 2),
    (0, 1),
    (-1, 2),
    (-1, 1),
    (-2, 1),
    (-1, 0),
    (-2, -1),
    (-1, -1),
    (-1, -2),
    (0, -1),
    (1, -2),
    (1, -1),
    (2, -1),
];
/// Höchstens so viele Punkte je Seite
const MOST: f32 = 180.0;
/// Was ein Meter Straße zusätzlich kostet, die einen Meter über oder unter dem Boden liegt. Wächst mit dem Quadrat
const EARTH: f32 = 0.07;
/// Mehr Einschnitt oder Damm als so viele Meter gibt es nur, wenn es sonst keinen Weg gibt
const DEEPEST: f32 = 16.0;
/// Stufen dieses Abstands, nach oben und unten je drei, gelten als verschiedene Zustände
const LAYER: f32 = 4.0;
const LAYERS: usize = 7;
const STATES: usize = MOVES.len() * LAYERS;
/// Ein Meter Brücke
const BRIDGE: f32 = 7.0;
/// Kurven um eine und um zwei Richtungen, in Schritten des Rasters
const BENDS: [f32; 3] = [0.0, 0.12, 0.7];

/// Wonach sie sucht
pub(crate) struct Seek<'a> {
    /// Höhe des Bodens, Abstand der Punkte
    pub height: &'a (dyn Fn(Vec2, f32) -> f32 + Sync),
    pub wet: &'a (dyn Fn(Vec2) -> bool + Sync),
    /// Halbe Kante des Landes: Weiter hinaus geht sie nur, wo ihre Punkte liegen
    pub half: f32,
    /// Größte Steigung als Anteil
    pub grade: f32,
    pub width: f32,
}
struct Map {
    lo: Vec2,
    step: f32,
    nx: usize,
    nz: usize,
    h: Vec<f32>,
    /// Kosten je Meter: steiler Boden und Wasser
    dear: Vec<f32>,
}
#[derive(Clone, Copy)]
struct State {
    cost: f32,
    /// Höhe der Straße
    y: f32,
    back: u32,
    done: bool,
}
impl Map {
    fn cell(&self, p: Vec2) -> usize {
        let c = ((p - self.lo) / self.step).round().max(Vec2::ZERO);
        (c.y as usize).min(self.nz - 1) * self.nx + (c.x as usize).min(self.nx - 1)
    }
    fn place(&self, i: usize) -> Vec2 {
        self.lo + Vec2::new((i % self.nx) as f32, (i / self.nx) as f32) * self.step
    }
}
impl Seek<'_> {
    /// Punkte zwischen `a` und `b`, ohne diese beiden. `dir`: Richtung, aus der sie kommt, danach die, in der sie ankommt
    pub fn leg(&self, a: Vec2, b: Vec2, dir: &mut Option<usize>) -> Vec<Vec2> {
        let m = self.map(a, b);
        let (from, to) = (m.cell(a), m.cell(b));
        let tries = [(*dir, DEEPEST), (*dir, f32::MAX), (None, f32::MAX)];
        let run = tries.iter().find_map(|(dir, deepest)| self.search(&m, from, to, *dir, *deepest));
        let Some(run) = run else { return vec![] };
        let mut p: Vec<Vec2> = run.iter().map(|s| m.place(s / STATES)).collect();
        let last = p.len() - 1;
        (p[0], p[last]) = (a, b);
        // Das Raster kennt nur 16 Richtungen: Dazwischen läuft sie in Zacken, die glättet das. Der erste Punkt bleibt
        // liegen, wenn sie schon eine Richtung hat, sonst zöge ihn die Kurve danach wieder zurück
        let first = if dir.is_some() { 2 } else { 1 };
        for _ in 0..2 {
            let old = p.clone();
            for i in first..last {
                p[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) * 0.25;
            }
        }
        p.truncate(last);
        p.drain(..1);
        // Zu nah an den Enden knickt die Kurve
        p.retain(|q| q.distance(a).min(q.distance(b)) > m.step * 0.9);
        *dir = Some(facing(b - *p.last().unwrap_or(&a)));
        p
    }
    fn map(&self, a: Vec2, b: Vec2) -> Map {
        let room = a.distance(b) * 0.5 + 150.0;
        let edge = Vec2::splat(self.half);
        let lo = (a.min(b) - room).max(-edge).min(a.min(b));
        let hi = (a.max(b) + room).min(edge).max(a.max(b));
        let step = (self.width * 1.5 + 3.0).clamp(6.0, 16.0).max((hi - lo).max_element() / MOST);
        let n = ((hi - lo) / step).ceil();
        let (nx, nz) = (n.x as usize + 1, n.y as usize + 1);
        let mut m = Map { lo, step, nx, nz, h: vec![], dear: vec![] };
        m.h = (0..nx * nz).into_par_iter().map(|i| (self.height)(m.place(i), step)).collect();
        m.dear = (0..nx * nz)
            .into_par_iter()
            .map(|i| {
                let (x, z) = (i % nx, i / nx);
                let h = |x: usize, z: usize| m.h[z.min(nz - 1) * nx + x.min(nx - 1)];
                let g = Vec2::new(h(x + 1, z) - h(x.saturating_sub(1), z), h(x, z + 1) - h(x, z.saturating_sub(1)));
                let steep = (g / (2.0 * step)).length_squared().min(4.0);
                1.0 + 0.6 * steep + if (self.wet)(m.place(i)) { BRIDGE } else { 0.0 }
            })
            .collect();
        m
    }
    /// Ein Zustand ist Punkt × [`STATES`] + Richtung × [`LAYERS`] + Stufe
    fn search(&self, m: &Map, from: usize, to: usize, dir: Option<usize>, deepest: f32) -> Option<Vec<usize>> {
        if from == to {
            return None;
        }
        let grade = self.grade.clamp(0.02, 1.0);
        let goal = m.place(to);
        // So viel kostet der Rest mindestens
        let rest = |i: usize, y: f32| m.place(i).distance(goal).max((y - m.h[to]).abs() / grade);
        let layer = |off: f32| ((off / LAYER).round() + 3.0).clamp(0.0, (LAYERS - 1) as f32) as usize;
        let mut all = vec![State { cost: f32::MAX, y: 0.0, back: u32::MAX, done: false }; m.h.len() * STATES];
        let mut heap = BinaryHeap::new();
        for d in (0..MOVES.len()).filter(|d| dir.is_none_or(|o| *d == o)) {
            let s = from * STATES + d * LAYERS + layer(0.0);
            (all[s].cost, all[s].y) = (0.0, m.h[from]);
            heap.push(Reverse((rest(from, m.h[from]).to_bits(), s as u32)));
        }
        while let Some(Reverse((_, s))) = heap.pop() {
            let s = s as usize;
            let State { cost, y, done, back } = all[s];
            if done {
                continue;
            }
            all[s].done = true;
            let (i, d) = (s / STATES, s % STATES / LAYERS);
            if i == to {
                let mut run = vec![s];
                while all[run[run.len() - 1]].back != u32::MAX {
                    run.push(all[run[run.len() - 1]].back as usize);
                }
                run.reverse();
                return Some(run);
            }
            let (x, z) = ((i % m.nx) as i32, (i / m.nx) as i32);
            // Aus einem Punkt der Datei geht sie so hinaus, wie sie hineinkam
            let bends = if back == u32::MAX && dir.is_some() { 3 } else { 5 };
            for by in [0, 1, 15, 2, 14].into_iter().take(bends) {
                let e = (d + by) % MOVES.len();
                let (a, b) = (x + MOVES[e].0, z + MOVES[e].1);
                if a < 0 || b < 0 || a >= m.nx as i32 || b >= m.nz as i32 {
                    continue;
                }
                let k = b as usize * m.nx + a as usize;
                let length = Vec2::new(MOVES[e].0 as f32, MOVES[e].1 as f32).length() * m.step;
                let climb = length * grade;
                let high = m.h[k].clamp(y - climb, y + climb);
                let off = high - m.h[k];
                if off.abs() > deepest {
                    continue;
                }
                let effort = (high - y) / climb;
                let end = if k == to { off.abs() * 60.0 } else { 0.0 };
                let next = cost
                    + length * (m.dear[k] + 0.5 * effort * effort + EARTH * off * off)
                    + BENDS[turn(d, e)] * m.step
                    + end;
                let t = k * STATES + e * LAYERS + layer(off);
                if !all[t].done && next < all[t].cost {
                    all[t] = State { cost: next, y: high, back: s as u32, done: false };
                    heap.push(Reverse(((next + rest(k, high)).to_bits(), t as u32)));
                }
            }
        }
        None
    }
}
/// Die Richtung, die am besten passt
fn facing(v: Vec2) -> usize {
    let fit = |d: &usize| Vec2::new(MOVES[*d].0 as f32, MOVES[*d].1 as f32).normalize().dot(v);
    (0..MOVES.len()).max_by(|a, b| fit(a).total_cmp(&fit(b))).unwrap_or(0)
}
/// So viele Richtungen liegen dazwischen
fn turn(a: usize, b: usize) -> usize {
    let d = (a + MOVES.len() - b) % MOVES.len();
    d.min(MOVES.len() - d)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seek<'a>(height: &'a (dyn Fn(Vec2, f32) -> f32 + Sync), wet: &'a (dyn Fn(Vec2) -> bool + Sync)) -> Seek<'a> {
        Seek { height, wet, half: 1000.0, grade: 0.1, width: 6.0 }
    }
    fn length(p: &[Vec2]) -> f32 {
        p.windows(2).map(|w| w[0].distance(w[1])).sum()
    }
    #[test]
    fn on_even_ground_it_goes_straight() {
        let (a, b) = (Vec2::new(-300.0, 20.0), Vec2::new(300.0, -40.0));
        let p = seek(&|_, _| 3.0, &|_| false).leg(a, b, &mut None);
        let all: Vec<Vec2> = [a].into_iter().chain(p).chain([b]).collect();
        assert!(length(&all) < a.distance(b) * 1.06, "{}", length(&all));
    }
    #[test]
    fn it_climbs_a_slope_in_bends() {
        // 47 Prozent bergauf, erlaubt sind zehn
        let hill = |p: Vec2, _: f32| (p.x * 0.47).clamp(-50.0, 50.0);
        let (a, b) = (Vec2::new(-170.0, 0.0), Vec2::new(170.0, 0.0));
        let p = seek(&hill, &|_| false).leg(a, b, &mut None);
        let all: Vec<Vec2> = [a].into_iter().chain(p).chain([b]).collect();
        // Hundert Meter Höhe brauchen einen Kilometer
        assert!(length(&all) > 950.0, "{}", length(&all));
        // Nirgends muss sie tief in den Berg
        let d = crate::desc::SplineDesc {
            kind: crate::desc::SplineKind::Road,
            rows: all.iter().map(|p| format!("{} {}\n", p.x, p.y)).collect(),
            ..Default::default()
        };
        let way = crate::way::Way::new(&d, |x, z| hill(Vec2::new(x, z), 0.0)).unwrap();
        let deep = way.points().map(|s| (s.pos.y - hill(Vec2::new(s.pos.x, s.pos.z), 0.0)).abs()).fold(0.0, f32::max);
        assert!(deep < 12.0, "{deep}");
    }
    #[test]
    fn it_goes_around_a_lake() {
        let lake = |p: Vec2| p.length() < 90.0;
        let p = seek(&|_, _| 0.0, &lake).leg(Vec2::new(-300.0, 5.0), Vec2::new(300.0, 0.0), &mut None);
        assert!(p.iter().all(|p| p.length() > 80.0), "{p:?}");
    }
    #[test]
    fn it_leaves_a_point_the_way_it_came() {
        let (even, dry) = (|_: Vec2, _: f32| 0.0, |_: Vec2| false);
        let s = seek(&even, &dry);
        let mut dir = None;
        s.leg(Vec2::new(-200.0, 0.0), Vec2::ZERO, &mut dir);
        assert_eq!(dir, Some(0));
        let p = s.leg(Vec2::ZERO, Vec2::new(-200.0, 60.0), &mut dir);
        assert!(p[0].x > 0.0, "{:?}", &p[..3]);
    }
}
