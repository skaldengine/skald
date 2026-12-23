//! Alles Feste in Säulen zerlegen: je Zelle eine Liste voller Abschnitte, von unten nach oben.
use super::{Frame, Site};
use glam::Vec3;

/// Voller Abschnitt einer Säule
#[derive(Clone, Copy, Debug)]
pub(super) struct Span {
    pub lo: f32,
    pub hi: f32,
    /// y der Normale seiner Oberseite, 0 = keine Fläche zum Stehen
    pub flat: f32,
}
pub(super) struct Columns {
    pub start: Vec<u32>,
    pub spans: Vec<Span>,
}
impl Columns {
    pub fn at(&self, k: usize) -> &[Span] {
        &self.spans[self.start[k] as usize..self.start[k + 1] as usize]
    }
}
/// Ein Dreieck in einer Säule
#[derive(Clone, Copy)]
struct Hit {
    col: u32,
    shape: u32,
    lo: f32,
    hi: f32,
    ny: f32,
}
/// Flächen, die flacher sind, gelten als Ober- oder Unterseite
const FACE: f32 = 0.08;
/// Liegt unter einer Oberseite erst weiter unten die nächste, ist die obere nur ein dünnes Blatt und kein Klotz
const SHEET: f32 = 0.7;

pub(super) fn columns(site: &Site, f: &Frame) -> Columns {
    let mut hits = vec![];
    for (k, s) in site.shapes.iter().enumerate() {
        s.tris.iter().for_each(|t| raster(f, k as u32, t, &mut hits));
    }
    let n = f.w * f.w;
    let mut count = vec![0u32; n + 1];
    hits.iter().for_each(|h| count[h.col as usize + 1] += 1);
    (0..n).for_each(|k| count[k + 1] += count[k]);
    let mut at = count.clone();
    let mut sorted = vec![Hit { col: 0, shape: 0, lo: 0.0, hi: 0.0, ny: 0.0 }; hits.len()];
    for h in hits {
        let k = &mut at[h.col as usize];
        sorted[*k as usize] = h;
        *k += 1;
    }
    let mut out = Columns { start: vec![0], spans: vec![] };
    let mut list = vec![];
    for k in 0..n {
        list.clear();
        let mine = &mut sorted[count[k] as usize..count[k + 1] as usize];
        mine.sort_by(|a, b| a.shape.cmp(&b.shape).then(b.hi.total_cmp(&a.hi)));
        mine.chunk_by(|a, b| a.shape == b.shape).for_each(|c| fill(c, &mut list));
        let p = f.center(k % f.w, k / f.w);
        if let Some((y, ny)) = (site.land)(p.x, p.z) {
            // Unter dem Gelände ist nichts, außer dem Boden einer Höhle
            let air = |h: f32| (site.hollow)(p.with_y(h + 0.3));
            list.retain(|s: &Span| s.hi >= y - 0.02 || air(s.hi));
            if !(site.hollow)(p.with_y(y)) {
                list.push(Span { lo: y - 1.0, hi: y, flat: ny });
            }
        }
        join(&mut list, &mut out.spans);
        out.start.push(out.spans.len() as u32);
    }
    out
}
/// Eine Form in einer Säule: Was zwischen Ober- und Unterseite liegt, ist voll. `h` läuft von oben nach unten.
fn fill(h: &[Hit], out: &mut Vec<Span>) {
    for (i, a) in h.iter().enumerate() {
        let mut lo = a.lo;
        if a.ny > FACE
            && let Some(b) = h[i + 1..].iter().find(|b| b.ny < -FACE)
            && !h[i + 1..].iter().any(|m| m.ny > FACE && m.hi > b.hi && m.hi < a.hi - SHEET)
        {
            lo = lo.min(b.lo);
        }
        out.push(Span { lo: lo.min(a.hi - 0.04), hi: a.hi, flat: a.ny.max(0.0) });
    }
}
/// Überlappende Abschnitte zusammenlegen
fn join(list: &mut [Span], out: &mut Vec<Span>) {
    list.sort_by(|a, b| a.lo.total_cmp(&b.lo).then(a.hi.total_cmp(&b.hi)));
    let first = out.len();
    for s in list {
        match out[first..].last_mut() {
            Some(t) if s.lo <= t.hi + 0.01 => {
                let near = (s.hi - t.hi).abs() < 0.12;
                t.flat = if near {
                    t.flat.max(s.flat)
                } else if s.hi > t.hi {
                    s.flat
                } else {
                    t.flat
                };
                t.hi = t.hi.max(s.hi);
            }
            _ => out.push(*s),
        }
    }
}

/// Vieleck beim Zuschneiden
#[derive(Clone, Copy)]
struct Clip {
    p: [Vec3; 9],
    n: usize,
}
impl Clip {
    fn new() -> Self {
        Self { p: [Vec3::ZERO; 9], n: 0 }
    }
    fn add(&mut self, p: Vec3) {
        if self.n < 9 {
            self.p[self.n] = p;
            self.n += 1;
        }
    }
    /// An der Ebene `achse = at` teilen: der Teil davor und der dahinter
    fn split(&self, axis: usize, at: f32) -> (Self, Self) {
        let (mut a, mut b) = (Self::new(), Self::new());
        for i in 0..self.n {
            let (p, q) = (self.p[i], self.p[(i + 1) % self.n]);
            let (d, e) = (p[axis] - at, q[axis] - at);
            if d <= 0.0 {
                a.add(p);
            }
            if d >= 0.0 {
                b.add(p);
            }
            if d * e < 0.0 {
                let m = p + (q - p) * (d / (d - e));
                a.add(m);
                b.add(m);
            }
        }
        (a, b)
    }
    fn range(&self, axis: usize) -> (f32, f32) {
        let it = self.p[..self.n].iter().map(|p| p[axis]);
        it.fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
    }
}
/// Berührt ein senkrechtes Dreieck die Zelle nur am Rand, von außen? `n`: seine Normale auf dieser Achse
fn outside(n: f32, lo: f32, hi: f32) -> bool {
    hi - lo < 0.02 && ((n > 0.5 && hi < 0.02) || (n < -0.5 && lo > 0.98))
}
fn raster(f: &Frame, shape: u32, t: &[Vec3; 3], out: &mut Vec<Hit>) {
    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    let ny = n.y;
    let mut rest = Clip::new();
    // In Zellen rechnen, der Rand der Kachel liegt auf ganzen Zahlen
    t.iter().for_each(|p| rest.add(Vec3::new((p.x - f.x) / f.cell, p.y, (p.z - f.z) / f.cell)));
    let w = f.w as i32;
    let (z0, z1) = rest.range(2);
    let (x0, x1) = rest.range(0);
    if z1 < 0.0 || x1 < 0.0 || z0 >= w as f32 || x0 >= w as f32 {
        return;
    }
    if z0 < 0.0 {
        rest = rest.split(2, 0.0).1;
    }
    for z in (z0.floor() as i32).max(0)..=(z1.floor() as i32).min(w - 1) {
        let (mut row, behind) = rest.split(2, (z + 1) as f32);
        rest = behind;
        if row.n < 3 {
            continue;
        }
        let (a, b) = row.range(0);
        if a < 0.0 {
            row = row.split(0, 0.0).1;
        }
        for x in (a.floor() as i32).max(0)..=(b.floor() as i32).min(w - 1) {
            let (cell, behind) = row.split(0, (x + 1) as f32);
            row = behind;
            if cell.n >= 3 {
                let (lo, hi) = cell.range(1);
                // Randberührung zählt nicht, sonst wächst jeder Klotz um eine Zelle
                let (xa, xb) = cell.range(0);
                let (za, zb) = cell.range(2);
                let thin = match ny.abs() > FACE {
                    true => (xb - xa) < 0.02 || (zb - za) < 0.02,
                    // Eine Wand genau auf der Grenze gehört nur der Zelle, in der ihr Körper steht
                    false => outside(n.x, xa - x as f32, xb - x as f32) || outside(n.z, za - z as f32, zb - z as f32),
                };
                if !thin {
                    out.push(Hit { col: (z * w + x) as u32, shape, lo, hi, ny });
                }
            }
        }
    }
}
