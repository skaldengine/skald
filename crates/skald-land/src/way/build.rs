//! Aus wenigen Punkten einer Datei eine glatte Linie machen: Lauf, Höhe, Breite, Neigung.
use super::{
    Point, STEP, Way,
    find::{blocks, groups},
};
use crate::desc::{Knot, SplineDesc, SplineKind};
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};

impl Way {
    /// `ground`: Höhe des Bodens, dem sie folgt, wo die Datei nichts anderes sagt
    pub fn new(d: &SplineDesc, ground: impl Fn(f32, f32) -> f32) -> Result<Self> {
        Self::through(d, &d.knots()?, ground)
    }
    /// Durch diese Punkte statt durch die der Datei
    pub(crate) fn through(d: &SplineDesc, knots: &[Knot], ground: impl Fn(f32, f32) -> f32) -> Result<Self> {
        ensure!(!d.closed || knots.len() >= 3, "[[spline]] '{}': a closed line needs three rows or more", d.name);
        let (line, marks) = smooth(knots, d.closed);
        let lift = |k: &Knot| k.y.is_some();
        let wide = spread(&marks, knots, |k| Some(k.width.unwrap_or(d.width())), d.closed, line.len());
        let mut y = if d.kind == SplineKind::Cable {
            hanging(d, &line, knots, &marks, &ground)
        } else {
            heights(d, &line, &ground)
        };
        if knots.iter().any(lift) {
            // Vorgegebene Höhen ziehen die Linie an sich, dazwischen gleitend
            let off = |k: &Knot, i: usize| k.y.map(|v| v - y[i]);
            let pull = spread_at(&marks, knots, off, d.closed, line.len());
            y.iter_mut().zip(pull).for_each(|(y, p)| *y += p);
        }
        y.iter_mut().for_each(|y| *y += d.lift);
        let step = plan_length(&line) / (line.len() - 1) as f32;
        let curve = curves(&line, step, d.closed);
        let bank = banks(d, &curve, knots, &marks);
        let point = |i: usize| Point {
            pos: Vec3::new(line[i].x, y[i], line[i].y),
            width: wide[i].max(0.0),
            bank: bank[i],
            curve: curve[i],
        };
        Ok(Self::from_points((0..line.len()).map(point).collect(), step, d.closed))
    }
    fn from_points(points: Vec<Point>, step: f32, closed: bool) -> Self {
        let blocks = blocks(&points);
        Self { groups: groups(&blocks), blocks, points, step, closed }
    }
    /// Aus einem fertigen Lauf, zum Beispiel dem eines Flusses: x, y, z, Breite in beliebigem Abstand
    pub fn from_line(line: &[[f32; 4]]) -> Self {
        let mut run = vec![0.0f32];
        for w in line.windows(2) {
            run.push(run[run.len() - 1] + Vec2::new(w[1][0] - w[0][0], w[1][2] - w[0][2]).length());
        }
        let length = run[run.len() - 1].max(STEP);
        let n = (length / STEP).ceil().max(1.0) as usize;
        let step = length / n as f32;
        let mut k = 0;
        let mut flat = vec![];
        let mut rest = vec![];
        for i in 0..=n {
            let s = i as f32 * step;
            while k + 2 < line.len() && run[k + 1] < s {
                k += 1;
            }
            let t = ((s - run[k]) / (run[k + 1] - run[k]).max(1e-6)).clamp(0.0, 1.0);
            let v: [f32; 4] = std::array::from_fn(|c| line[k][c] + (line[k + 1][c] - line[k][c]) * t);
            flat.push(Vec2::new(v[0], v[2]));
            rest.push((v[1], v[3]));
        }
        let curve = curves(&flat, step, false);
        let point = |i: usize| Point {
            pos: Vec3::new(flat[i].x, rest[i].0, flat[i].y),
            width: rest[i].1,
            bank: 0.0,
            curve: curve[i],
        };
        Self::from_points((0..=n).map(point).collect(), step, false)
    }
}

/// Nur der Lauf, alle halben Meter ein Punkt
pub(crate) fn curve(p: &[Vec2]) -> Vec<Vec2> {
    let k: Vec<Knot> = p.iter().map(|p| Knot { x: p.x, z: p.y, width: None, bank: None, y: None }).collect();
    smooth(&k, false).0
}
/// Weiche Linie durch alle Punkte, gleichmäßig unterteilt. Dazu die Nummer des Punkts auf ihr für jeden der Datei
fn smooth(k: &[Knot], closed: bool) -> (Vec<Vec2>, Vec<usize>) {
    let p: Vec<Vec2> = k.iter().map(|k| Vec2::new(k.x, k.z)).collect();
    let n = p.len();
    let at = |i: isize| {
        if closed {
            return p[i.rem_euclid(n as isize) as usize];
        }
        // Vor dem Anfang geht es gespiegelt weiter, damit die Kurve gerade beginnt
        match i {
            i if i < 0 => p[0] * 2.0 - p[1],
            i if i >= n as isize => p[n - 1] * 2.0 - p[n - 2],
            i => p[i as usize],
        }
    };
    // Zentripetale Kurve nach Catmull und Rom: keine Schleifen, auch wenn Punkte verschieden weit auseinanderliegen
    let (mut fine, mut marks) = (vec![], vec![]);
    let parts = if closed { n } else { n - 1 };
    for i in 0..parts as isize {
        let q = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        marks.push(fine.len());
        let steps = (q[1].distance(q[2]) / 0.25).ceil().max(4.0) as usize;
        fine.extend((0..steps).map(|k| centripetal(q, k as f32 / steps as f32)));
    }
    marks.push(fine.len());
    fine.push(at(parts as isize));
    // Gleiche Abstände
    let mut run = vec![0.0f32];
    for w in fine.windows(2) {
        run.push(run[run.len() - 1] + w[0].distance(w[1]));
    }
    let length = run[run.len() - 1];
    let count = (length / STEP).round().max(1.0) as usize;
    let mut j = 0;
    let line: Vec<Vec2> = (0..=count)
        .map(|i| {
            let s = length * i as f32 / count as f32;
            while j + 2 < fine.len() && run[j + 1] < s {
                j += 1;
            }
            fine[j].lerp(fine[j + 1], ((s - run[j]) / (run[j + 1] - run[j]).max(1e-6)).clamp(0.0, 1.0))
        })
        .collect();
    let marks = marks.iter().map(|m| ((run[*m] / length * count as f32).round() as usize).min(count)).collect();
    (line, marks)
}
fn centripetal([a, b, c, d]: [Vec2; 4], t: f32) -> Vec2 {
    let k = |a: Vec2, b: Vec2| a.distance(b).sqrt().max(1e-3);
    let (t0, t1) = (0.0, k(a, b));
    let t2 = t1 + k(b, c);
    let t3 = t2 + k(c, d);
    let t = t1 + (t2 - t1) * t;
    let mix = |a: Vec2, b: Vec2, x: f32, y: f32| a * ((y - t) / (y - x)) + b * ((t - x) / (y - x));
    let (p, q, r) = (mix(a, b, t0, t1), mix(b, c, t1, t2), mix(c, d, t2, t3));
    mix(mix(p, q, t0, t2), mix(q, r, t1, t3), t1, t2)
}
fn plan_length(l: &[Vec2]) -> f32 {
    l.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Werte an den Punkten der Datei weich auf die ganze Linie verteilen. Punkte ohne Wert zählen nicht
fn spread(marks: &[usize], k: &[Knot], v: impl Fn(&Knot) -> Option<f32>, closed: bool, n: usize) -> Vec<f32> {
    spread_at(marks, k, |k, _| v(k), closed, n)
}
fn spread_at(marks: &[usize], k: &[Knot], v: impl Fn(&Knot, usize) -> Option<f32>, closed: bool, n: usize) -> Vec<f32> {
    let mut set: Vec<(isize, f32)> =
        marks.iter().enumerate().filter_map(|(i, m)| Some((*m as isize, v(&k[i % k.len()], *m)?))).collect();
    if set.is_empty() {
        return vec![0.0; n];
    }
    if closed {
        let round = n as isize - 1;
        let (first, last) = (set[0], set[set.len() - 1]);
        set.insert(0, (last.0 - round, last.1));
        set.push((first.0 + round, first.1));
    }
    let mut j = 0;
    (0..n as isize)
        .map(|i| {
            while j + 1 < set.len() && set[j + 1].0 <= i {
                j += 1;
            }
            let (a, b) = (set[j], set[(j + 1).min(set.len() - 1)]);
            let t = if b.0 > a.0 { ((i - a.0) as f32 / (b.0 - a.0) as f32).clamp(0.0, 1.0) } else { 0.0 };
            a.1 + (b.1 - a.1) * t * t * (3.0 - 2.0 * t)
        })
        .collect()
}

/// Ein Seil hängt von Punkt zu Punkt, nur dort kennt es den Boden
fn hanging(d: &SplineDesc, l: &[Vec2], k: &[Knot], marks: &[usize], ground: &impl Fn(f32, f32) -> f32) -> Vec<f32> {
    // Vorgegebene Höhen zählen ohne `lift`, der kommt am Ende auf alles
    let high = |i: usize| k[i % k.len()].y.unwrap_or_else(|| ground(l[marks[i]].x, l[marks[i]].y));
    let mut y = vec![0.0; l.len()];
    for i in 0..marks.len() - 1 {
        let (a, b, from, to) = (marks[i], marks[i + 1], high(i), high(i + 1));
        for (n, y) in y[a..=b].iter_mut().enumerate() {
            let t = n as f32 / (b - a).max(1) as f32;
            *y = from + (to - from) * t - d.sag * 4.0 * t * (1.0 - t);
        }
    }
    y
}
/// Höhe der Linie: der Boden, geglättet und nirgends steiler als erlaubt
fn heights(d: &SplineDesc, line: &[Vec2], ground: &impl Fn(f32, f32) -> f32) -> Vec<f32> {
    let mut y: Vec<f32> = line.iter().map(|p| ground(p.x, p.y)).collect();
    let step = plan_length(line) / (line.len() - 1) as f32;
    let grade = d.grade();
    if grade.is_infinite() {
        return y;
    }
    // Kuppen und Senken so weit ausrunden, wie die Straße breit ist
    let round = ((d.width() * 1.5 + 4.0) / step) as usize;
    blur(&mut y, round, d.closed);
    // Hülle von oben und von unten mit genau dieser Steigung. Ihre Mitte ist auch nirgends steiler: halb Einschnitt,
    // halb Damm
    let (mut hi, mut lo) = (y.clone(), y);
    let n = hi.len();
    for _ in 0..if d.closed { 2 } else { 1 } {
        for i in 1..n {
            hi[i] = hi[i].max(hi[i - 1] - grade * step);
            lo[i] = lo[i].min(lo[i - 1] + grade * step);
        }
        for i in (0..n - 1).rev() {
            hi[i] = hi[i].max(hi[i + 1] - grade * step);
            lo[i] = lo[i].min(lo[i + 1] + grade * step);
        }
        if d.closed {
            (hi[0], lo[0]) = (hi[0].max(hi[n - 1]), lo[0].min(lo[n - 1]));
            (hi[n - 1], lo[n - 1]) = (hi[0], lo[0]);
        }
    }
    let mut y: Vec<f32> = hi.iter().zip(&lo).map(|(a, b)| (a + b) * 0.5).collect();
    blur(&mut y, round, d.closed);
    y
}
/// Dreimal gemittelt ist fast eine Glocke. An offenen Enden bleibt der Wert stehen
pub(crate) fn blur(y: &mut Vec<f32>, r: usize, closed: bool) {
    let n = y.len() as isize;
    if r == 0 || n < 3 {
        return;
    }
    for _ in 0..3 {
        let at = |i: isize| if closed { y[i.rem_euclid(n - 1) as usize] } else { y[i.clamp(0, n - 1) as usize] };
        let r = r as isize;
        let mut sum: f64 = (-r..=r).map(|i| at(i) as f64).sum();
        let mut out = Vec::with_capacity(y.len());
        for i in 0..n {
            out.push((sum / (2 * r + 1) as f64) as f32);
            sum += at(i + r + 1) as f64 - at(i - r) as f64;
        }
        *y = out;
    }
}
/// Krümmung aus drei Punkten, über ein paar Meter gemittelt
fn curves(l: &[Vec2], step: f32, closed: bool) -> Vec<f32> {
    let n = l.len() as isize;
    let at = |i: isize| l[if closed { i.rem_euclid(n - 1) } else { i.clamp(0, n - 1) } as usize];
    let mut c: Vec<f32> = (0..n)
        .map(|i| {
            let i = if closed { i } else { i.clamp(1, (n - 2).max(1)) };
            let (a, b) = (at(i) - at(i - 1), at(i + 1) - at(i));
            let turn = a.perp_dot(b).atan2(a.dot(b));
            if turn.is_finite() { turn / step } else { 0.0 }
        })
        .collect();
    blur(&mut c, (3.0 / step) as usize, closed);
    c
}
/// Neigung in Kurven: von selbst, oder wie die Datei sie vorgibt
fn banks(d: &SplineDesc, curve: &[f32], k: &[Knot], marks: &[usize]) -> Vec<f32> {
    let own = |c: f32| {
        if d.camber <= 0.0 {
            return 0.0;
        }
        let v = d.speed / 3.6;
        let want = if d.speed > 0.0 { (v * v * c / 9.81).atan().to_degrees() } else { d.camber * c * 120.0 };
        want.clamp(-d.camber, d.camber)
    };
    let mut b: Vec<f32> = curve.iter().map(|c| own(*c)).collect();
    // Die Neigung kommt vor der Kurve und geht nach ihr
    blur(&mut b, 24, d.closed);
    if k.iter().any(|k| k.bank.is_some()) {
        let off = |k: &Knot, i: usize| k.bank.map(|v| v - b[i]);
        let pull = spread_at(marks, k, off, d.closed, b.len());
        b.iter_mut().zip(pull).for_each(|(b, p)| *b += p);
    }
    b
}
