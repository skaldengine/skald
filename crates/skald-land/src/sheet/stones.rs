//! Trockenmauern: einzelne Steine in Lagen, die sich versetzen, oben aufgestellte Decksteine. Dahinter liegt ein dunkler
//! Kern, sonst sähe man durch die Fugen. Angestoßen wird gegen den glatten Körper, der unsichtbar darin steckt.
use super::{
    Point, Sheet,
    parts::beside,
    sweep::{cap, cut, strokes, sweep},
};
use crate::{
    line::Line,
    noise::{fbm, hash, next, smooth},
};
use glam::{Vec2, Vec3};

/// So tief liegt der Kern hinter den Steinen, und so weit reicht ihr Rand in ihn hinein
const CORE: f32 = 0.045;
const DEEP: f32 = 0.08;
/// Halbe Fuge
const JOINT: f32 = 0.004;
/// Tiefer in der Erde liegt keiner mehr
const BURIED: f32 = -0.35;
/// Ecken eines Steins längs und in der Höhe
const ALONG: [f32; 5] = [-1.0, -0.8, 0.05, 0.8, 1.0];
const TALL: [f32; 4] = [-1.0, -0.7, 0.7, 1.0];

pub(super) struct Wall<'a> {
    l: &'a Line,
    /// Querschnitt, wie er in der Datei steht
    own: Vec<[f32; 2]>,
    size: f32,
    seed: u32,
    /// Ab hier stehen die Decksteine, und so hoch sind sie etwa
    crest: f32,
    cope: f32,
    /// Höhen der Lagen, eine mehr als Lagen
    rows: Vec<f32>,
}
/// Ein Platz in seiner Lage, von wo bis wo
struct Bed {
    from: f32,
    to: f32,
}
/// Wohin die Fläche zeigt, auf der ein Stein sitzt
struct Face {
    right: Vec3,
    up: Vec3,
    out: Vec3,
}

impl<'a> Wall<'a> {
    pub fn new(l: &'a Line, own: &[[f32; 2]]) -> Self {
        let size = l.desc.stones.clamp(0.12, 1.2);
        let ys = || own.iter().map(|p| p[1]);
        let (low, top) = (ys().fold(f32::MAX, f32::min), ys().fold(f32::MIN, f32::max));
        let low = low.max(BURIED).min(top - 0.1);
        let cope = (size * 0.6).min((top - low) * 0.3);
        let crest = top - cope;
        let seed = l.name.bytes().fold(0x51D_7E1Au32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        // Unten liegen die großen
        let mut dice = hash(1, 0, seed);
        let mut rows = vec![low];
        while let Some(y) = rows.last().copied().filter(|y| *y < crest - 0.01) {
            let t = (y - low) / (crest - low).max(0.01);
            let high = size * 0.5 * (1.25 - 0.45 * t) * (0.8 + 0.4 * next(&mut dice));
            rows.push(if crest - y - high < size * 0.2 { crest } else { y + high });
        }
        Self { l, own: own.to_vec(), size, seed, crest, cope, rows }
    }
    /// Stelle im Querschnitt → Welt. Die Mauer hat sich gesetzt: Sie lehnt mal hierhin, mal dorthin
    fn at(&self, s: f32, x: f32, y: f32) -> Vec3 {
        let up = (y / (self.crest + self.cope).max(0.1)).clamp(0.0, 1.3);
        let calm = if self.l.way.closed() {
            let w = self.l.way.wrap(s);
            smooth(0.0, 4.0, w.min(self.l.way.length() - w))
        } else {
            1.0
        };
        let wave = |k: f32, long: f32| fbm(Vec2::new(s / long, k), self.seed, 2, 0.5, 0.0) * up * calm;
        beside(self.l, s, cut(x + wave(3.5, 4.0) * 0.06, y + wave(9.5, 3.0) * self.cope * 0.6, 0.0))
    }
    /// Linke und rechte Seite in dieser Höhe
    fn flanks(&self, y: f32) -> [f32; 2] {
        let mut out = [f32::MAX, f32::MIN];
        for (k, a) in self.own.iter().enumerate() {
            let b = self.own[(k + 1) % self.own.len()];
            if (a[1] - y) * (b[1] - y) > 0.0 {
                continue;
            }
            let t = if (b[1] - a[1]).abs() < 1e-5 { 0.0 } else { (y - a[1]) / (b[1] - a[1]) };
            let x = a[0] + (b[0] - a[0]) * t;
            out = [out[0].min(x), out[1].max(x)];
        }
        if out[0] > out[1] { [0.0; 2] } else { out }
    }
    /// Steine einer Lage oder die Decksteine, über die ganze Länge. `turn`: jede Seite hat ihre eigenen Fugen
    fn beds(&self, row: Option<usize>, turn: i32) -> Vec<Bed> {
        let long = self.l.way.length();
        let mut dice = hash(row.map_or(-1, |r| r as i32), turn, self.seed ^ 0x2F1);
        // Decksteine stehen hochkant, dicht an dicht
        let mean = if row.is_some() { self.size } else { self.size * 0.42 };
        let first = if self.l.way.closed() { next(&mut dice) * mean } else { 0.0 };
        let mut out = vec![];
        let mut from = first;
        // Der erste ist oft ein halber: So liegen Fugen nicht übereinander
        let mut size = mean * (0.45 + next(&mut dice));
        while from < first + long - 1e-3 {
            let rest = first + long - from;
            let to = if rest < size + mean * 0.45 { first + long } else { from + size };
            out.push(Bed { from, to });
            (from, size) = (to, mean * (0.55 + 0.9 * next(&mut dice)));
        }
        out
    }
    /// Alles, was man zwischen `a` und `b` sieht. `ends`: Dort ist die Mauer zu Ende
    pub fn lay(&self, o: &mut Sheet, [a, b]: [f32; 2], ends: [bool; 2]) {
        self.core(o, [a, b], ends);
        let way = &self.l.way;
        let here = |b0: &Bed| {
            let mid = (b0.from + b0.to) * 0.5;
            let mid = if way.closed() { way.wrap(mid) } else { mid };
            (a..b).contains(&mid)
        };
        for row in 0..self.rows.len() - 1 {
            for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                for bed in self.beds(Some(row), k as i32).iter().filter(|b| here(b)) {
                    self.stretcher(o, bed, row, side);
                }
            }
            for (k, s) in [a, b].into_iter().enumerate().filter(|e| ends[e.0]) {
                self.header(o, row, s, k == 1);
            }
        }
        self.beds(None, 2).iter().filter(|b| here(b)).for_each(|b| self.coping(o, b));
    }
    fn core(&self, o: &mut Sheet, [a, b]: [f32; 2], ends: [bool; 2]) {
        let top = self.crest + self.cope * 0.3;
        let slim = |p: &[f32; 2]| [p[0] - p[0].signum() * CORE.min(p[0].abs()), p[1].min(top)];
        let slim: Vec<[f32; 2]> = self.own.iter().map(slim).collect();
        let section = strokes(&slim, self.l.desc.tile);
        let [a, b] = [a + if ends[0] { CORE } else { 0.0 }, b - if ends[1] { CORE } else { 0.0 }];
        let place = |s: f32, c: super::sweep::Cut| self.at(s, c.x, c.y);
        sweep(o, [a, b], self.l.desc.tile, |_| section.clone(), place);
        for (end, s) in [(0, a), (1, b)].into_iter().filter(|e| ends[e.0]) {
            cap(o, s, &section, end == 1, place);
        }
        o.points.iter_mut().for_each(|p| p.ink = [70, 70]);
    }
    /// Würfel für einen Stein, unabhängig davon, in welchem Stück er liegt
    fn dice(&self, what: i32, s: f32) -> u32 {
        hash((s * 1000.0) as i32, what, self.seed ^ 0x77C)
    }
    /// Ein Stein, der längs in der Mauer liegt
    fn stretcher(&self, o: &mut Sheet, bed: &Bed, row: usize, side: f32) {
        let (y0, y1) = (self.rows[row], self.rows[row + 1]);
        let (s, y) = ((bed.from + bed.to) * 0.5, (y0 + y1) * 0.5);
        let p = self.l.way.at(s);
        let out = Vec3::new(-p.dir.z, 0.0, p.dir.x).normalize_or(Vec3::X) * side;
        let edge = |y: f32| if side < 0.0 { self.flanks(y)[0] } else { self.flanks(y)[1] };
        let at = |a: f32, b: f32, d: f32| self.at(s + a, edge((y + b).clamp(y0, y1)) + side * d, y + b);
        let f = Face { right: p.dir, up: Vec3::Y, out };
        let half = [(bed.to - bed.from) * 0.5, (y1 - y0) * 0.5];
        stone(o, half, self.dice(row as i32 * 2 + i32::from(side > 0.0), s), self.l.desc.tile, &f, at);
    }
    /// Steine, die man am Ende der Mauer von vorn sieht
    fn header(&self, o: &mut Sheet, row: usize, s: f32, end: bool) {
        let (y0, y1) = (self.rows[row], self.rows[row + 1]);
        let y = (y0 + y1) * 0.5;
        let [l, r] = self.flanks(y);
        let count = ((r - l) / self.size).round().max(1.0);
        let p = self.l.way.at(s);
        let (dir, way) = if end { (p.dir, 1.0) } else { (-p.dir, -1.0) };
        let right = Vec3::new(-p.dir.z, 0.0, p.dir.x).normalize_or(Vec3::X);
        let wide = (r - l) / count;
        for k in 0..count as i32 {
            let x = l + (k as f32 + 0.5) * wide;
            let at = |a: f32, b: f32, d: f32| self.at(s + way * d, x + a, y + b);
            let f = Face { right, up: Vec3::Y, out: dir };
            let dice = self.dice(1000 + row as i32 * 16 + k, s + way);
            stone(o, [wide * 0.5, (y1 - y0) * 0.5], dice, self.l.desc.tile, &f, at);
        }
    }
    /// Ein Deckstein: quer über die ganze Breite, jeder anders hoch und etwas geneigt
    fn coping(&self, o: &mut Sheet, bed: &Bed) {
        let s = (bed.from + bed.to) * 0.5;
        let mut h = self.dice(-7, s);
        let mut dice = || next(&mut h);
        let [l, r] = self.flanks(self.crest);
        let (l, r) = (l - 0.03 * dice(), r + 0.03 * dice());
        let (low, high) = (self.crest - 0.03, self.cope * (0.75 + 0.65 * dice()) + 0.03);
        let (mid, w) = ((l + r) * 0.5, r - l);
        let (tilt, slope) = ((dice() - 0.5) * 0.3 * high, (dice() - 0.5) * 0.3);
        let (ink, shift) = (tone(dice()), Vec2::new(dice(), dice()) * 7.0);
        let ring: [[f32; 2]; 7] =
            [[-0.5, 0.0], [-0.5, 0.55], [-0.34, 0.92], [0.0, 1.0], [0.34, 0.9], [0.5, 0.5], [0.5, 0.0]];
        let half = (bed.to - bed.from) * 0.5 - JOINT;
        let p = self.l.way.at(s);
        let right = Vec3::new(-p.dir.z, 0.0, p.dir.x).normalize_or(Vec3::X);
        let first = o.points.len() as u32;
        for (i, t) in [-1.0f32, -0.7, 0.7, 1.0].into_iter().enumerate() {
            let rim = i == 0 || i == 3;
            let k = if rim { 0.86 } else { 1.0 };
            for [x, y] in ring {
                let (x, y) = (x * w * k * (0.96 + 0.08 * dice()), y * high * k * (1.0 + slope * x));
                let normal = right * (x / w * 2.0) + Vec3::Y * (y / high) + p.dir * (t * if rim { 1.0 } else { 0.15 });
                o.points.push(Point {
                    pos: self.at(s + t * half + tilt * y / high, mid + x, low + y) - o.origin,
                    normal: normal.normalize_or(Vec3::Y),
                    uv: (Vec2::new(t * half, x.abs() + y) + shift) / self.l.desc.tile.max(0.01),
                    ink: [if y < high * 0.3 || rim { 150 } else { 255 }, ink],
                });
            }
        }
        for i in 0..3 {
            for k in 0..6 {
                let q = first + i * 7 + k;
                quad(o, [q, q + 1, q + 7, q + 8]);
            }
        }
        for (q, out) in [(first, -p.dir), (first + 21, p.dir)] {
            (1..6).for_each(|k| face(o, [q, q + k, q + k + 1], out));
        }
    }
}
/// Farbton eines Steins, um den der anderen herum
fn tone(luck: f32) -> u8 {
    (128.0 + (luck - 0.5) * 170.0) as u8
}
/// Ein Stein, von dem man nur eine Seite sieht. `at`: Meter nach rechts, nach oben und nach außen → Welt
fn stone(o: &mut Sheet, half: [f32; 2], seed: u32, tile: f32, f: &Face, at: impl Fn(f32, f32, f32) -> Vec3) {
    let mut h = seed;
    let mut dice = || next(&mut h);
    let half = half.map(|x| (x - JOINT).max(0.01));
    let (thick, lean, roll) = (0.022 * dice(), (dice() - 0.5) * 0.024, (dice() - 0.5) * 0.08);
    let (ink, shift) = (tone(dice()), Vec2::new(dice(), dice()) * 7.0);
    let first = o.points.len() as u32;
    let (nx, ny) = (ALONG.len(), TALL.len());
    for (j, v) in TALL.into_iter().enumerate() {
        for (i, u) in ALONG.into_iter().enumerate() {
            let (x, y) = (i == 0 || i == nx - 1, j == 0 || j == ny - 1);
            let rim = x || y;
            let k = if x && y { 0.86 } else { 1.0 };
            let a = half[0] * (u * k + (dice() - 0.5) * 0.1);
            let b = half[1] * (v * k + (dice() - 0.5) * 0.16);
            let (a, b) = (a - b * roll, b + a * roll);
            let d = if rim { -DEEP } else { thick + lean * v + (dice() - 0.5) * 0.014 };
            let side = |on: bool, t: f32| if on { t.signum() } else { t * 0.25 };
            let normal = f.right * side(x, u) + f.up * side(y, v) + f.out * if rim { 0.4 } else { 1.0 };
            o.points.push(Point {
                pos: at(a, b, d) - o.origin,
                normal: normal.normalize_or(f.out),
                uv: (Vec2::new(a, b) + shift) / tile.max(0.01),
                ink: [if rim { 90 } else { 255 }, ink],
            });
        }
    }
    let nx = nx as u32;
    for j in 0..ny as u32 - 1 {
        for i in 0..nx - 1 {
            let q = first + j * nx + i;
            quad(o, [q, q + 1, q + nx, q + nx + 1]);
        }
    }
}
/// Zwei Dreiecke, die dorthin zeigen, wohin ihre Normalen zeigen
fn quad(o: &mut Sheet, [a, b, c, d]: [u32; 4]) {
    let out: Vec3 = [a, b, c, d].iter().map(|i| o.points[*i as usize].normal).sum();
    face(o, [a, b, d], out);
    face(o, [a, d, c], out);
}
fn face(o: &mut Sheet, [a, b, c]: [u32; 3], out: Vec3) {
    let p = |i: u32| o.points[i as usize].pos;
    let n = (p(b) - p(a)).cross(p(c) - p(a));
    o.tris.push(if n.dot(out) < 0.0 { [a, c, b] } else { [a, b, c] });
}
