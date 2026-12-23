//! Aus Flächen die fertige Kachel machen: Umrisse in Vielecke teilen, Nachbarn verbinden, die Karte füllen.
use super::{
    Frame,
    contour::{GATE as OUT, Pt, WALL, simplify, trace},
    floor::Floor,
    merge::merge,
    triangles::{P, triangulate},
};
use crate::{
    Body, Raster,
    tile::{GATE, Poly, SHUT, Tile},
};
use glam::Vec3;
use std::collections::HashMap;

/// Größte Abweichung von einer Wand in Zellen
const SMOOTH: f32 = 1.2;

/// Eine Fläche in Vielecken, dazu Höhe und Art ihrer Randkanten
struct Patch {
    polys: Vec<Vec<P>>,
    y: HashMap<P, f32>,
    label: HashMap<(P, P), u32>,
}
pub(super) fn tile(fl: &Floor, regions: u16, b: &Body, f: &Frame, r: &Raster) -> Tile {
    let origin = (((f.x / f.cell).round() as i32 + f.rim as i32), ((f.z / f.cell).round() as i32 + f.rim as i32));
    let at = (origin.0.div_euclid(r.cells as i32), origin.1.div_euclid(r.cells as i32));
    let mut t = Tile { at, ..Default::default() };
    let mut area = vec![0u8; regions as usize + 1];
    fl.cells.iter().for_each(|c| area[c.region as usize] = c.area);
    let mut knots: HashMap<P, Vec<u16>> = HashMap::new();
    let mut labels = vec![];
    let mut first = vec![0u16];
    for (k, loops) in trace(fl, f, regions).into_iter().enumerate() {
        if let Some(p) = [SMOOTH, 0.0].iter().find_map(|w| patch(&loops, *w)) {
            for q in &p.polys {
                if t.polys.len() >= 4094 || t.ring.len() + q.len() >= 65000 {
                    break;
                }
                let start = t.ring.len() as u16;
                for (i, c) in q.iter().enumerate() {
                    let y = p.y[c];
                    let have = knots.entry(*c).or_default();
                    let v = have.iter().copied().find(|v| (t.verts[*v as usize].y - y).abs() < b.height * 0.5);
                    let v = v.unwrap_or_else(|| {
                        let (x, z) = ((origin.0 + c.0) as f32 * f.cell, (origin.1 + c.1) as f32 * f.cell);
                        t.verts.push(Vec3::new(x, y, z));
                        have.push(t.verts.len() as u16 - 1);
                        t.verts.len() as u16 - 1
                    });
                    t.ring.push(v);
                    labels.push(p.label.get(&(*c, q[(i + 1) % q.len()])).copied());
                }
                let mid = t.ring[start as usize..].iter().map(|v| t.verts[*v as usize]).sum::<Vec3>() / q.len() as f32;
                t.polys.push(Poly { first: start, n: q.len() as u8, area: area[k + 1], island: 0, mid });
            }
        }
        first.push(t.polys.len() as u16);
    }
    join(&mut t, &labels);
    islands(&mut t);
    chart(&mut t, fl, f, &first);
    t
}
fn patch(loops: &[Vec<Pt>], wall: f32) -> Option<Patch> {
    let mut p = Patch { polys: vec![], y: HashMap::new(), label: HashMap::new() };
    let (mut outline, mut holes) = (vec![], vec![]);
    for raw in loops {
        let mut l = simplify(raw, wall);
        if l.len() < 3 {
            l = simplify(raw, 0.0);
        }
        for (i, a) in l.iter().enumerate() {
            let b = &l[(i + 1) % l.len()];
            p.y.insert((a.x, a.z), a.y);
            p.label.insert(((a.x, a.z), (b.x, b.z)), a.label);
        }
        let line: Vec<P> = l.iter().map(|p| (p.x, p.z)).collect();
        if turn(raw) > 0 { outline = line } else { holes.push(line) }
    }
    p.polys = merge(triangulate(outline, holes)?);
    Some(p)
}
/// Doppelte Fläche, negativ bei Löchern
fn turn(l: &[Pt]) -> i64 {
    (0..l.len())
        .map(|i| {
            let (a, b) = (&l[i], &l[(i + 1) % l.len()]);
            a.x as i64 * b.z as i64 - b.x as i64 * a.z as i64
        })
        .sum()
}
/// Nachbarn über gemeinsame Kanten finden. `labels`: Art der Kante, `None` im Inneren einer Fläche
fn join(t: &mut Tile, labels: &[Option<u32>]) {
    let mut at: HashMap<(u16, u16), u16> = HashMap::new();
    let ends = |t: &Tile, p: &Poly, k: usize| {
        let (f, n) = (p.first as usize, p.n as usize);
        (t.ring[f + k], t.ring[f + (k + 1) % n])
    };
    for (i, p) in t.polys.iter().enumerate() {
        at.extend((0..p.n as usize).map(|k| (ends(t, p, k), i as u16)));
    }
    let mut near = vec![SHUT; t.ring.len()];
    for p in &t.polys {
        for k in 0..p.n as usize {
            let (a, b) = ends(t, p, k);
            near[p.first as usize + k] = match labels[p.first as usize + k] {
                Some(WALL) => SHUT,
                Some(l) if l >= OUT => GATE | (l - OUT) as u16,
                _ => at.get(&(b, a)).copied().unwrap_or(SHUT),
            };
        }
    }
    t.near = near;
}
fn islands(t: &mut Tile) {
    let mut seen = vec![false; t.polys.len()];
    for i in 0..t.polys.len() {
        if seen[i] {
            continue;
        }
        let (mut open, n) = (vec![i], t.islands);
        t.islands += 1;
        seen[i] = true;
        while let Some(i) = open.pop() {
            t.polys[i].island = n;
            let p = t.polys[i];
            for k in 0..p.n as usize {
                let m = t.beside(&p, k) as usize;
                if m < GATE as usize && !seen[m] {
                    seen[m] = true;
                    open.push(m);
                }
            }
        }
    }
}
/// Karte mit halber Auflösung: zu jedem Feld die Stockwerke und ihr Vieleck
fn chart(t: &mut Tile, fl: &Floor, f: &Frame, first: &[u16]) {
    let n = (f.w - 2 * f.rim).div_ceil(2);
    // Höhe, Fläche, bestes Vieleck und wie tief der Ort darin liegt
    let mut all: Vec<Vec<(f32, u16, u16, f32)>> = vec![vec![]; n * n];
    for (k, list) in all.iter_mut().enumerate() {
        let (i, j) = (f.rim + k % n * 2, f.rim + k / n * 2);
        for (di, dj) in [(0, 0), (1, 1), (1, 0), (0, 1)] {
            let (x, z) = (i + di, j + dj);
            if x >= f.w - f.rim || z >= f.w - f.rim {
                continue;
            }
            for c in &fl.cells[fl.column(z * f.w + x)] {
                if c.region != 0 && !list.iter().any(|l| (l.0 - c.y).abs() < 0.6) {
                    list.push((c.y, c.region, SHUT, f32::MIN));
                }
            }
        }
    }
    let size = f.cell * 2.0;
    let (x0, z0) = (f.x + f.rim as f32 * f.cell, f.z + f.rim as f32 * f.cell);
    for r in 1..first.len() {
        for q in first[r - 1]..first[r] {
            let p = t.polys[q as usize];
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            (0..p.n as usize).for_each(|k| (lo, hi) = (lo.min(t.corner(&p, k)), hi.max(t.corner(&p, k))));
            let cell = |v: f32, o: f32| (((v - o) / size).floor() as i32).clamp(0, n as i32 - 1) as usize;
            for j in cell(lo.z - size, z0)..=cell(hi.z + size, z0) {
                for i in cell(lo.x - size, x0)..=cell(hi.x + size, x0) {
                    let at = Vec3::new(x0 + (i as f32 + 0.5) * size, 0.0, z0 + (j as f32 + 0.5) * size);
                    let Some(e) = all[j * n + i].iter_mut().find(|e| e.1 == r as u16) else { continue };
                    let d = t.depth(&p, at);
                    if d > e.3 {
                        (e.2, e.3) = (q, d);
                    }
                }
            }
        }
    }
    let lists = all.into_iter().map(|l| l.into_iter().filter(|e| e.2 != SHUT).map(|e| (e.0, e.2)).collect());
    t.lay_map(n, size, lists.collect());
}
