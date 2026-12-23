//! Das Netz aus Kacheln: Nachbarn über Kachelgrenzen verbinden, Orte finden.
use crate::{
    Raster, flat, onto, side,
    tile::{GATE, Jump, Poly, SHUT, Tile},
};
use glam::Vec3;
use std::sync::Arc;

/// Vieleck im ganzen Netz: Kachel und Nummer darin
pub type Ref = u32;
pub const NONE: Ref = u32::MAX;
const BITS: u32 = 12;

pub(crate) fn join(slot: usize, poly: u16) -> Ref {
    (slot as u32) << BITS | poly as u32
}
pub fn split(r: Ref) -> (usize, usize) {
    ((r >> BITS) as usize, (r & ((1 << BITS) - 1)) as usize)
}
/// Ort auf dem Netz
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub poly: Ref,
}
/// Weg aus einem Vieleck in eins der Nachbarkachel, durch das Stück a–b der Kante `edge`
#[derive(Clone, Copy, Debug)]
pub(crate) struct Gate {
    pub poly: u16,
    pub edge: u8,
    pub to: Ref,
    pub a: Vec3,
    pub b: Vec3,
}
/// Sprung mit gefundenem Ziel
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hop {
    pub jump: Jump,
    pub to: Ref,
}
#[derive(Default)]
pub(crate) struct Slot {
    pub tile: Option<Arc<Tile>>,
    pub gates: Vec<Gate>,
    pub hops: Vec<Hop>,
    /// Erste Nummer seiner Vielecke und Inseln, wenn man alle durchzählt
    pub first: u32,
    pub isle: u32,
}
pub struct Mesh {
    pub raster: Raster,
    /// Ecke des Rechtecks aus Kacheln und seine Kanten
    pub corner: (i32, i32),
    pub size: (i32, i32),
    pub(crate) slots: Vec<Slot>,
    /// Sprünge aus der Szene
    given: Vec<Jump>,
    pub polys: u32,
    pub isles: u32,
    /// Zusammenhang der Inseln, siehe `coarse`
    pub(crate) parts: Vec<u32>,
    /// Zählt mit jeder Änderung hoch
    pub version: u32,
}

impl Mesh {
    pub fn new(raster: Raster, corner: (i32, i32), size: (i32, i32)) -> Self {
        let slots = (0..size.0 * size.1).map(|_| Slot::default()).collect();
        let (given, parts) = (vec![], vec![]);
        Self { raster, corner, size, slots, given, polys: 0, isles: 0, parts, version: 0 }
    }
    pub fn slot(&self, t: (i32, i32)) -> Option<usize> {
        let (x, z) = (t.0 - self.corner.0, t.1 - self.corner.1);
        (x >= 0 && z >= 0 && x < self.size.0 && z < self.size.1).then(|| (z * self.size.0 + x) as usize)
    }
    pub fn tile_of(&self, slot: usize) -> (i32, i32) {
        let s = slot as i32;
        (self.corner.0 + s % self.size.0, self.corner.1 + s / self.size.0)
    }
    pub fn tile(&self, slot: usize) -> Option<&Arc<Tile>> {
        self.slots[slot].tile.as_ref()
    }
    pub fn count(&self) -> usize {
        self.slots.iter().filter(|s| s.tile.is_some()).count()
    }
    pub fn give(&mut self, jumps: Vec<Jump>) {
        self.given = jumps;
        self.rejoin((0..self.slots.len()).collect());
    }
    /// Fertige Kacheln einsetzen. Alles außerhalb des Rechtecks fällt weg.
    pub fn set(&mut self, tiles: Vec<Arc<Tile>>) {
        let mut near = vec![];
        for t in tiles {
            let Some(s) = self.slot(t.at) else { continue };
            let at = t.at;
            near.extend((-1..=1).flat_map(|x| (-1..=1).map(move |z| (at.0 + x, at.1 + z))));
            self.slots[s].tile = Some(t);
        }
        let mut list: Vec<usize> = near.into_iter().filter_map(|t| self.slot(t)).collect();
        list.sort_unstable();
        list.dedup();
        self.rejoin(list);
    }
    fn rejoin(&mut self, list: Vec<usize>) {
        for s in &list {
            self.slots[*s].gates = self.gates(*s);
        }
        for s in &list {
            self.slots[*s].hops = self.hops(*s);
        }
        (self.polys, self.isles) = (0, 0);
        for s in &mut self.slots {
            (s.first, s.isle) = (self.polys, self.isles);
            if let Some(t) = &s.tile {
                self.polys += t.polys.len() as u32;
                self.isles += t.islands as u32;
            }
        }
        self.parts = self.connect();
        self.version += 1;
    }
    /// Übergänge in die vier Nachbarkacheln: Kanten auf derselben Linie, die sich überdecken
    fn gates(&self, slot: usize) -> Vec<Gate> {
        const STEP: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
        let Some(t) = &self.slots[slot].tile else { return vec![] };
        let at = self.tile_of(slot);
        let mut out = vec![];
        for (s, (dx, dz)) in STEP.iter().enumerate() {
            let Some(m) = self.slot((at.0 + dx, at.1 + dz)) else { continue };
            let Some(o) = &self.slots[m].tile else { continue };
            let axis = if *dx != 0 { 2 } else { 0 };
            let theirs: Vec<_> = o.edges().filter(|e| e.2 == GATE | ((s as u16 + 2) & 3)).collect();
            for (poly, edge, _) in t.edges().filter(|e| e.2 == GATE | s as u16) {
                let (a, b) = t.edge(&t.polys[poly as usize], edge);
                for (p, e, _) in &theirs {
                    let (c, d) = o.edge(&o.polys[*p as usize], *e);
                    let on = |q: Vec3, r: Vec3, v: f32| q.lerp(r, ((v - q[axis]) / (r[axis] - q[axis])).clamp(0.0, 1.0));
                    let lo = a[axis].min(b[axis]).max(c[axis].min(d[axis]));
                    let hi = a[axis].max(b[axis]).min(c[axis].max(d[axis]));
                    let mid = (lo + hi) * 0.5;
                    if hi - lo < self.raster.cell * 0.5 || (on(a, b, mid).y - on(c, d, mid).y).abs() > 0.9 {
                        continue;
                    }
                    let (u, v) = if a[axis] < b[axis] { (lo, hi) } else { (hi, lo) };
                    out.push(Gate { poly, edge: edge as u8, to: join(m, *p), a: on(a, b, u), b: on(a, b, v) });
                }
            }
        }
        out.sort_by_key(|g| (g.poly, g.edge, g.to));
        out
    }
    fn hops(&self, slot: usize) -> Vec<Hop> {
        let Some(t) = &self.slots[slot].tile else { return vec![] };
        let near = |p: Vec3| self.nearest(p, 0.7, 0.6).map_or(NONE, |s| s.poly);
        let mut out: Vec<Hop> = t.jumps.iter().map(|j| Hop { jump: *j, to: near(j.to) }).collect();
        for j in &self.given {
            let Some(from) = self.nearest(j.from, 1.0, 1.0).filter(|s| split(s.poly).0 == slot) else { continue };
            let Some(to) = self.nearest(j.to, 1.0, 1.0) else { continue };
            let jump = Jump { from: from.at, to: to.at, poly: split(from.poly).1 as u16, ..*j };
            out.push(Hop { jump, to: to.poly });
        }
        out.retain(|h| h.to != NONE && h.to != join(slot, h.jump.poly));
        out.sort_by_key(|h| h.jump.poly);
        out
    }

    pub(crate) fn get(&self, r: Ref) -> Option<(&Tile, &Poly)> {
        let (s, p) = split(r);
        let t = self.slots.get(s)?.tile.as_deref()?;
        Some((t, t.polys.get(p)?))
    }
    pub fn area(&self, r: Ref) -> u8 {
        self.get(r).map_or(0, |(_, p)| p.area)
    }
    pub fn center(&self, r: Ref) -> Vec3 {
        self.get(r).map_or(Vec3::ZERO, |(_, p)| p.mid)
    }
    /// Durchgehende Nummern von Vieleck und Insel
    pub(crate) fn number(&self, r: Ref) -> usize {
        self.slots[split(r).0].first as usize + split(r).1
    }
    pub(crate) fn isle(&self, r: Ref) -> usize {
        self.get(r).map_or(0, |(_, p)| self.slots[split(r).0].isle as usize + p.island as usize)
    }
    /// Höhe des Netzes an dieser Stelle eines Vielecks
    pub fn height(&self, s: Spot) -> f32 {
        let Some((t, p)) = self.get(s.poly) else { return s.at.y };
        let (i, j) = self.square(t, s.at);
        let plane = t.plane(p, s.at);
        let mut best: Option<f32> = None;
        for (di, dj) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let own = t.stand(i + di, j + dj).filter(|e| e.1 as usize == split(s.poly).1).map(|e| e.0);
            let other = t.stand(i + di, j + dj).map(|e| e.0).filter(|y| (y - plane).abs() < 0.6);
            best = own.chain(other).next();
            if best.is_some() {
                break;
            }
        }
        best.unwrap_or(plane)
    }
    fn square(&self, t: &Tile, p: Vec3) -> (i32, i32) {
        let s = self.raster.size();
        let f = |v: f32, k: i32| ((v - k as f32 * s) / t.field.max(1e-3)).floor() as i32;
        (f(p.x, t.at.0), f(p.z, t.at.1))
    }
    /// Nächste Stelle des Netzes, höchstens `wide` Meter daneben und `high` darüber oder darunter
    pub fn nearest(&self, p: Vec3, wide: f32, high: f32) -> Option<Spot> {
        let step = self.raster.cell * 2.0;
        let rings = (wide / step).ceil() as i32;
        let mut best: Option<(f32, Spot)> = None;
        for r in 0..=rings {
            // Weiter außen kann nichts Näheres liegen
            if best.is_some_and(|b| ((r - 1) as f32 * step).max(0.0).powi(2) > b.0) {
                break;
            }
            for i in -r..=r {
                let across = if i.abs() == r { 1 } else { (2 * r).max(1) };
                for j in (-r..=r).step_by(across as usize) {
                    let q = p + Vec3::new(i as f32 * step, 0.0, j as f32 * step);
                    self.probe(p, q, high, wide, &mut best);
                }
            }
        }
        best.map(|b| b.1)
    }
    fn probe(&self, p: Vec3, q: Vec3, high: f32, wide: f32, best: &mut Option<(f32, Spot)>) {
        let Some(s) = self.slot((self.raster.tile(q.x), self.raster.tile(q.z))) else { return };
        let Some(t) = &self.slots[s].tile else { return };
        let (i, j) = self.square(t, q);
        for (y, n) in t.stand(i, j) {
            let dy = (y - p.y).abs();
            if dy > high {
                continue;
            }
            let at = t.clamp(&t.polys[n as usize], p);
            let d = flat(at - p).length_squared();
            // Höhe zählt mit, damit unter einer Brücke das richtige Stockwerk gewinnt
            let bad = d + (dy - 0.4).max(0.0).powi(2);
            if d.sqrt() <= wide && best.is_none_or(|b| bad < b.0) {
                *best = Some((bad, Spot { at: Vec3::new(at.x, y, at.z), poly: join(s, n) }));
            }
        }
    }
    /// Alle Wege aus einem Vieleck zu Fuß: Ziel, Kante, Durchgang
    pub(crate) fn exits(&self, r: Ref, mut f: impl FnMut(Ref, usize, Vec3, Vec3)) {
        let (s, i) = split(r);
        let Some((t, p)) = self.get(r) else { return };
        for k in 0..p.n as usize {
            let n = t.beside(p, k);
            if n < GATE {
                let (a, b) = t.edge(p, k);
                f(join(s, n), k, a, b);
            } else if n != SHUT {
                let g = &self.slots[s].gates;
                let from = g.partition_point(|g| (g.poly, g.edge) < (i as u16, k as u8));
                let mine = g[from..].iter().take_while(|g| (g.poly, g.edge) == (i as u16, k as u8));
                mine.for_each(|g| f(g.to, k, g.a, g.b));
            }
        }
    }
    pub(crate) fn hops_of(&self, r: Ref) -> &[Hop] {
        let (s, i) = split(r);
        let h = &self.slots[s].hops;
        let from = h.partition_point(|h| (h.jump.poly as usize) < i);
        let n = h[from..].iter().take_while(|h| h.jump.poly as usize == i).count();
        &h[from..from + n]
    }
    /// Liegt der Ort noch auf seinem Vieleck? Nach einem Umbau muss man neu suchen.
    pub fn valid(&self, s: Spot) -> bool {
        self.get(s.poly).is_some_and(|(t, q)| t.depth(q, s.at) > -0.02 && (t.plane(q, s.at) - s.at.y).abs() < 1.5)
    }
    /// Kanten, an denen es nicht weitergeht, im Umkreis `reach` um den Ort. Das Freie liegt links von a → b.
    pub fn walls(&self, s: Spot, reach: f32, out: &mut Vec<(Vec3, Vec3)>) {
        out.clear();
        let mut seen = vec![s.poly];
        let mut at = 0;
        while let Some(&r) = seen.get(at) {
            at += 1;
            let Some((t, p)) = self.get(r) else { continue };
            let mut open = [0.0f32; 16];
            let mut next = vec![];
            self.exits(r, |n, k, a, b| {
                open[k & 15] += flat(b - a).length();
                if flat(onto(a, b, s.at).0 - s.at).length() < reach {
                    next.push(n);
                }
            });
            for k in 0..p.n as usize {
                let (a, b) = t.edge(p, k);
                let shut = open[k & 15] < flat(b - a).length() * 0.5;
                if shut && side(a, b, s.at) > -0.05 && flat(onto(a, b, s.at).0 - s.at).length() < reach {
                    out.push((a, b));
                }
            }
            for n in next {
                if seen.len() < 48 && !seen.contains(&n) {
                    seen.push(n);
                }
            }
        }
    }
    pub fn bytes(&self) -> usize {
        self.slots.iter().filter_map(|s| s.tile.as_ref()).map(|t| t.bytes()).sum()
    }
    /// Alle Kanten als Strecken, für die Anzeige: a, b, Fläche, Wand?
    pub fn lines(&self, at: Vec3, reach: f32) -> Vec<(Vec3, Vec3, u8, bool)> {
        let mut out = vec![];
        for t in self.slots.iter().filter_map(|s| s.tile.as_ref()) {
            for (p, k, n) in t.edges() {
                let q = &t.polys[p as usize];
                let (a, b) = t.edge(q, k);
                if flat(onto(a, b, at).0 - at).length() < reach && (n >= GATE || n > p) {
                    out.push((a, b, q.area, n == SHUT));
                }
            }
        }
        out
    }
    /// Alle Sprünge: Art, Anfang, Ende
    pub fn jumps(&self) -> impl Iterator<Item = &Jump> {
        self.slots.iter().flat_map(|s| s.hops.iter().map(|h| &h.jump))
    }
}
