//! Umrisse der Flächen: erst genau an den Zellen entlang, dann so gerade wie möglich.
use super::{
    Frame,
    floor::{Cell, Floor, NO, WAYS},
};

/// Hinter der Kante liegt nichts. Sonst die Nummer der Nachbarfläche oder `GATE` + Seite der Kachel.
pub(super) const WALL: u32 = 0;
pub(super) const GATE: u32 = 0x1_0000;

/// Ecke in Zellen ab der Ecke der Kachel. `label` gehört zur Kante, die hier beginnt.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pt {
    pub x: i32,
    pub z: i32,
    pub y: f32,
    pub label: u32,
}
/// Alle Umrisse je Fläche. Außen läuft gegen den Uhrzeigersinn (x rechts, z oben), Löcher mit ihm.
pub(super) fn trace(fl: &Floor, f: &Frame, count: u16) -> Vec<Vec<Vec<Pt>>> {
    let mut out = vec![vec![]; count as usize];
    // Bit je Seite: dort endet die Fläche
    let mut edge: Vec<u8> = fl.cells.iter().map(|c| ends(fl, c)).collect();
    for k in 0..f.w * f.w {
        for i in fl.column(k) {
            while edge[i] != 0 {
                let d = edge[i].trailing_zeros() as usize;
                let at = ((k % f.w) as i32, (k / f.w) as i32);
                out[fl.cells[i].region as usize - 1].push(walk(fl, f, &mut edge, i, at, d));
            }
        }
    }
    out
}
fn ends(fl: &Floor, c: &Cell) -> u8 {
    if c.region == 0 {
        return 0;
    }
    (0..4).filter(|d| c.next[*d] == NO || fl.cells[c.next[*d] as usize].region != c.region).map(|d| 1 << d).sum()
}
fn walk(fl: &Floor, f: &Frame, edge: &mut [u8], first: usize, at: (i32, i32), way: usize) -> Vec<Pt> {
    let (mut i, mut d, (mut x, mut z)) = (first, way, at);
    let mut out = vec![];
    let rim = f.rim as i32;
    loop {
        if edge[i] & (1 << d) != 0 {
            edge[i] &= !(1 << d);
            let (px, pz) = [(x, z + 1), (x + 1, z + 1), (x + 1, z), (x, z)][d];
            out.push(Pt { x: px - rim, z: pz - rim, y: corner(fl, i, d), label: label(fl, i, d) });
            d = (d + 1) & 3;
        } else {
            i = fl.cells[i].next[d] as usize;
            (x, z) = (x + WAYS[d].0, z + WAYS[d].1);
            d = (d + 3) & 3;
        }
        if i == first && d == way {
            break;
        }
    }
    out.reverse();
    out
}
fn label(fl: &Floor, i: usize, d: usize) -> u32 {
    let n = fl.cells[i].next[d];
    if n == NO {
        return WALL;
    }
    let n = &fl.cells[n as usize];
    match (n.area, n.region) {
        (0, _) => WALL,
        (_, 0) => GATE + d as u32,
        (_, r) => r as u32,
    }
}
/// Höhe an der Ecke zwischen den Seiten `d` und `d + 1`: Mittel der Zellen ringsum
fn corner(fl: &Floor, i: usize, d: usize) -> f32 {
    let e = (d + 1) & 3;
    let c = &fl.cells[i];
    let (mut y, mut n) = (c.y, 1.0);
    let mut seen = NO;
    for (a, b) in [(d, e), (e, d)] {
        if c.next[a] == NO {
            continue;
        }
        let m = &fl.cells[c.next[a] as usize];
        (y, n) = (y + m.y, n + 1.0);
        if m.next[b] != NO && m.next[b] != seen {
            seen = m.next[b];
            (y, n) = (y + fl.cells[seen as usize].y, n + 1.0);
        }
    }
    y / n
}

/// Erlaubte Abweichung in der Höhe, Meter
const RISE: f32 = 0.3;
/// Nur so viele Ecken behalten, dass keine Wand weiter als `wall` Zellen abweicht. Grenzen zwischen zwei Flächen
/// fallen von beiden Seiten gleich aus.
pub(super) fn simplify(raw: &[Pt], wall: f32) -> Vec<Pt> {
    let n = raw.len();
    let mut keep: Vec<usize> = (0..n).filter(|k| raw[(k + n - 1) % n].label != raw[*k].label).collect();
    if keep.len() < 2 {
        let key = |k: &usize| (raw[*k].x, raw[*k].z);
        let (a, b) = ((0..n).min_by_key(key).unwrap(), (0..n).max_by_key(key).unwrap());
        keep = vec![a.min(b), a.max(b)];
    }
    let mut out = vec![];
    for (i, a) in keep.iter().enumerate() {
        let b = keep[(i + 1) % keep.len()];
        let len = (b + n - a - 1) % n + 1;
        cut(raw, *a, len, wall, &mut out);
    }
    out
}
fn cut(raw: &[Pt], a: usize, len: usize, wall: f32, out: &mut Vec<Pt>) {
    let n = raw.len();
    let (p, q) = (raw[a], raw[(a + len) % n]);
    let label = p.label;
    let err = if label == WALL { wall } else { 1.2 };
    let first = (p.x, p.z) <= (q.x, q.z);
    let (dx, dz) = ((q.x - p.x) as f32, (q.z - p.z) as f32);
    let l2 = dx * dx + dz * dz;
    let mut best = (1.0, 0);
    for s in 1..len {
        let s = if first { s } else { len - s };
        let c = raw[(a + s) % n];
        let (cx, cz) = ((c.x - p.x) as f32, (c.z - p.z) as f32);
        let t = if l2 > 0.0 { ((cx * dx + cz * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let off = ((cx - t * dx).powi(2) + (cz - t * dz).powi(2)).sqrt() / err.max(0.01);
        let rise = (c.y - p.y - (q.y - p.y) * t).abs() / RISE;
        let bad = off.max(rise);
        if bad > best.0 + 1e-4 {
            best = (bad, s);
        }
    }
    if best.1 == 0 {
        out.push(p);
        return;
    }
    cut(raw, a, best.1, wall, out);
    cut(raw, (a + best.1) % n, len - best.1, wall, out);
}
