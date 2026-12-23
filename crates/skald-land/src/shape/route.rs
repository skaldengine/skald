//! Flüsse suchen sich ihren Weg: bergab, durch Täler, und wo ein Rücken im Weg ist, an der billigsten Stelle hindurch.
use crate::{
    desc::LayerDesc,
    field::{AROUND, Field, flood},
    line::Line,
    noise::{fbm, smooth},
    way::Way,
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Wohin er laufen darf
pub(crate) struct Ends<'a> {
    pub sea: Option<f32>,
    /// Abstand zum nächsten See, innen negativ
    pub shore: Option<&'a Field>,
    /// Höhe des Sees an einer Stelle
    pub level: &'a dyn Fn(Vec2) -> Option<f32>,
    /// Flüsse, die es schon gibt: In den ersten, den er trifft, mündet er
    pub rivers: &'a [Line],
}

/// Der fertige Lauf auf Höhe der Wasserfläche
pub(crate) fn route(f: &Field, d: &LayerDesc, e: &Ends, seed: u32) -> Result<Way> {
    let g = if f.n > 1025 { f.resized((f.n - 1) / (f.n - 1).div_ceil(1024) + 1) } else { f.clone() };
    let flow = flood(&g, |i| e.sea.is_some_and(|s| g.v[i] < s));
    let area = flow.area();
    let [w0, w1] = d.width.map_or([3.0, 12.0], |w| w.both()).map(|w| w.max(0.5));
    let wind = d.wind.unwrap_or(0.6).clamp(0.0, 1.0);
    let from = Vec2::from(d.from.context("from")?);
    ensure!(g.covers(from), "'from' lies outside the land");
    let n = g.n;
    let cost: Vec<f32> = (0..n * n)
        .map(|i| {
            let p = g.place(i % n, i / n);
            let wet = smooth(20.0f32.ln(), 3000f32.ln(), area[i].ln());
            1.0 + 3.0 * (1.0 - wet) + wind * 1.6 * (fbm(p / (w1 * 9.0 + 40.0), seed, 3, 0.5, 0.0) + 0.5).max(0.0)
        })
        .collect();
    let end = |i: usize| {
        let (x, y) = (i % n, i / n);
        let p = g.place(x, y);
        x == 0
            || y == 0
            || x == n - 1
            || y == n - 1
            || e.sea.is_some_and(|s| g.v[i] < s - 0.5)
            || e.shore.is_some_and(|s| s.linear(p) < -g.step && p.distance(from) > g.step * 8.0)
    };
    let mut cells: Vec<usize> = vec![];
    let mut a = g.cell(from);
    for goal in d.via.iter().chain(&d.to).map(|p| Some(Vec2::from(*p))).chain(d.to.is_none().then_some(None)) {
        let goal = goal.map(|p| g.cell(p)).map(|c| c.1 * n + c.0);
        let leg = search(&g, &flow.full, &cost, a.1 * n + a.0, |i| goal.map_or_else(|| end(i), |g| i == g))
            .context("the river finds no way")?;
        a = leg.last().map(|i| (i % n, i / n)).unwrap_or(a);
        cells.extend(leg.iter().skip(usize::from(!cells.is_empty())));
    }
    ensure!(cells.len() > 3, "the river is shorter than 3 points of the grid. Move 'from'");
    let mut plan = bend(&g, &cells, (w0 + w1) * 0.5, wind, seed);
    let mouth = plan.iter().enumerate().skip(8).find_map(|(i, p)| Some((i, joins(e.rivers, *p)?)));
    if let Some((i, _)) = mouth {
        plan.truncate(i + 1);
    }
    Ok(level(f, &plan, [w0, w1], e, mouth.map(|m| m.1)))
}
/// Wasserhöhe des Flusses, in dem die Stelle liegt
fn joins(rivers: &[Line], p: Vec2) -> Option<f32> {
    rivers.iter().find_map(|l| {
        let n = l.way.within(p, l.widest * 0.5)?;
        let s = l.way.at(n.s);
        (n.away < s.width * 0.42).then_some(s.pos.y)
    })
}
/// Dijkstra: Bergauf ist teuer, denn dort muss er sich eingraben
fn search(g: &Field, full: &[f32], cost: &[f32], from: usize, end: impl Fn(usize) -> bool) -> Option<Vec<usize>> {
    let n = g.n as isize;
    let mut best = vec![f32::MAX; full.len()];
    let mut back = vec![u32::MAX; full.len()];
    let mut heap = BinaryHeap::from([Reverse((0u32, from as u32))]);
    best[from] = 0.0;
    while let Some(Reverse((c, i))) = heap.pop() {
        let (c, i) = (f32::from_bits(c), i as usize);
        if c > best[i] {
            continue;
        }
        if end(i) {
            let mut path = vec![i];
            while back[path[path.len() - 1]] != u32::MAX {
                path.push(back[path[path.len() - 1]] as usize);
            }
            path.reverse();
            return Some(path);
        }
        let (x, y) = (i as isize % n, i as isize / n);
        for (dx, dy, l) in AROUND {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= n || b >= n {
                continue;
            }
            let k = (b * n + a) as usize;
            let up = (full[k] - full[i]).max(0.0);
            let next = c + l * g.step * cost[k] + up * 60.0;
            if next < best[k] {
                (best[k], back[k]) = (next, i as u32);
                heap.push(Reverse((next.to_bits(), k as u32)));
            }
        }
    }
    None
}
/// Aus den Punkten des Rasters eine weiche Linie, die im Flachen Schleifen zieht
fn bend(g: &Field, cells: &[usize], width: f32, wind: f32, seed: u32) -> Vec<Vec2> {
    let n = g.n;
    let every = ((width * 2.2 / g.step).ceil() as usize).max(2);
    let raw: Vec<Vec2> = cells.iter().map(|i| g.place(i % n, i / n)).collect();
    let last = raw.len() - 1;
    let mut knots: Vec<Vec2> = (0..=last)
        .step_by(every)
        .map(|i| {
            let r = every as isize;
            let near = (-r..=r).map(|k| raw[(i as isize + k).clamp(0, last as isize) as usize]);
            if i == 0 { raw[0] } else { near.sum::<Vec2>() / (2 * r + 1) as f32 }
        })
        .collect();
    if last % every > every / 2 {
        knots.push(raw[last])
    } else {
        *knots.last_mut().unwrap() = raw[last]
    }
    let old = knots.clone();
    let mut run = 0.0;
    for i in 1..old.len().saturating_sub(1) {
        let along = old[i + 1] - old[i - 1];
        run += old[i].distance(old[i - 1]);
        let fall = (g.linear(old[i - 1]) - g.linear(old[i + 1])).abs() / along.length().max(1.0);
        let flat = 1.0 - smooth(0.02, 0.09, fall);
        let v = fbm(Vec2::new(run / (width * 11.0), 7.3), seed, 2, 0.4, 0.0) * 2.0;
        knots[i] += along.perp().normalize_or_zero() * v * width * 2.4 * wind * flat;
    }
    crate::way::curve(&knots)
}
/// Die Wasserfläche: nie bergauf, knapp unter dem Boden daneben
fn level(f: &Field, plan: &[Vec2], [w0, w1]: [f32; 2], e: &Ends, mouth: Option<f32>) -> Way {
    let line: Vec<Vec2> = plan.iter().step_by(4).copied().chain(plan.last().copied()).collect();
    let last = line.len() - 1;
    let wide = |i: usize| w0 + (w1 - w0) * (i as f32 / last as f32).powf(0.6);
    let mut y = Vec::with_capacity(line.len());
    let mut low = f32::MAX;
    for (i, p) in line.iter().enumerate() {
        let along = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
        let side = along.perp().normalize_or_zero() * wide(i) * 0.5;
        let here = f.linear(*p).min(f.linear(*p + side)).min(f.linear(*p - side));
        low = low.min(here - 0.35);
        y.push(low);
    }
    crate::way::blur(&mut y, 5, false);
    let first = (e.level)(line[0]);
    let sink = mouth.or(e.sea.filter(|s| f.linear(line[last]) < s + 0.5)).or_else(|| (e.level)(line[last]));
    y.iter_mut().for_each(|y| {
        *y = y.max(sink.unwrap_or(f32::MIN)).min(first.unwrap_or(f32::MAX));
    });
    let mut all: Vec<[f32; 4]> = line.iter().zip(&y).enumerate().map(|(i, (p, y))| [p.x, *y, p.y, wide(i)]).collect();
    let end = line[last];
    let half = f.hi();
    if sink.is_none() && end.abs().max_element() > half - f.step * 3.0 {
        // Am Rand des Landes hört er nicht auf, er verschwindet zwischen den Bergen dahinter
        let out = if end.x.abs() > end.y.abs() { Vec2::X * end.x.signum() } else { Vec2::Y * end.y.signum() };
        for k in 1..=60 {
            let p = end + out * k as f32 * 10.0;
            all.push([p.x, y[last], p.y, w1]);
        }
    }
    Way::from_line(&all)
}

/// Bett, Ufer und Tal eines Flusses. `within`: so weit sucht es höchstens
pub(crate) fn carve(p: Vec2, h: f32, way: &Way, r: &crate::line::River, valley: bool, shore: f32) -> f32 {
    let widest = way.widest() * 0.5;
    let flat = if valley { r.valley } else { 0.0 };
    let Some(n) = way.within(p, widest + if valley { flat * 1.6 + 170.0 } else { 6.0 }) else { return h };
    let s = way.at(n.s);
    let (half, y) = (s.width * 0.5, s.pos.y);
    let over = n.away - half;
    if over <= 0.0 {
        let t = n.away / half.max(0.1);
        let deep = r.depth * (0.75 + 0.4 * fbm(p / (half * 3.0 + 2.0), 77, 2, 0.5, 0.0));
        return h.min(y - 0.05 - deep * (1.0 - t.powf(2.4)));
    }
    let bank = y + 0.4 * smooth(0.0, 1.4, over) - 0.05;
    let flat = flat * (0.7 + 0.9 * fbm(p / (r.valley * 2.5 + 30.0), 78, 3, 0.5, 0.0)).max(0.05);
    let t = (over - flat).max(0.0);
    let rise = if valley { over.min(flat) * 0.025 + t * 0.55 + t * t * 0.006 } else { over * 1.2 };
    let h = h.min(bank + rise);
    if shore < 3.0 {
        return h;
    }
    // Neben dem Wasser liegt der Boden nie tiefer als die Fläche
    let hold = bank - (over - 2.5).max(0.0) * 0.6;
    h.max(hold)
}
