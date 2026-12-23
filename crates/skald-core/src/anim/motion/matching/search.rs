//! Die nächste Zeile finden. Hüllquader über 16 und 64 Zeilen sparen fast alles: Ist schon der Quader weiter weg als das
//! Beste bisher, muss man seine Zeilen nicht ansehen. Das Ergebnis ist dasselbe wie beim Vergleich mit allen.
use super::{WIDTH, features::Row};

pub const SMALL: usize = 16;
pub const LARGE: usize = 64;

/// Kleinster und größter Wert je Merkmal
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    lo: Row,
    hi: Row,
}
/// Quader über je `n` Zeilen
pub fn bounds(rows: &[Row], n: usize) -> Vec<Bounds> {
    rows.chunks(n)
        .map(|c| {
            let mut b = Bounds { lo: c[0], hi: c[0] };
            for r in c {
                for (k, r) in r.iter().enumerate() {
                    (b.lo[k], b.hi[k]) = (b.lo[k].min(*r), b.hi[k].max(*r));
                }
            }
            b
        })
        .collect()
}
/// Abstand im Quadrat. Summiert in acht festen Bahnen, damit es überall dasselbe ergibt und trotzdem schnell ist
pub fn distance(a: &Row, b: &Row) -> f32 {
    let mut s = [0.0f32; 8];
    for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for k in 0..8 {
            let d = a[k] - b[k];
            s[k] += d * d;
        }
    }
    s.iter().sum()
}
fn outside(q: &Row, b: &Bounds) -> f32 {
    let mut s = [0.0f32; 8];
    for i in 0..WIDTH / 8 {
        for (k, s) in s.iter_mut().enumerate() {
            let k = i * 8 + k;
            let d = q[k] - q[k].clamp(b.lo[k], b.hi[k]);
            *s += d * d;
        }
    }
    s.iter().sum()
}
/// Beste Zeile, die besser ist als `best`. `open`: Darf man an diese Stelle springen?
pub fn nearest(
    rows: &[Row],
    small: &[Bounds],
    large: &[Bounds],
    q: &Row,
    mut best: f32,
    open: impl Fn(usize) -> bool,
) -> Option<(usize, f32)> {
    let mut hit = None;
    for (l, b) in large.iter().enumerate() {
        if outside(q, b) >= best {
            continue;
        }
        let per = LARGE / SMALL;
        for (s, b) in small.iter().enumerate().skip(l * per).take(per) {
            if outside(q, b) >= best {
                continue;
            }
            for (i, r) in rows.iter().enumerate().skip(s * SMALL).take(SMALL) {
                let d = distance(q, r);
                if d < best && open(i) {
                    (best, hit) = (d, Some((i, d)));
                }
            }
        }
    }
    hit
}
