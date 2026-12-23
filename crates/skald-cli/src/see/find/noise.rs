//! Unruhe in einem Bild, in dem sich nichts bewegt: Rauschen und Flackern, Feld für Feld.
use super::{Finding, Ground};
use crate::{
    engine::{Engine, Eye, Img},
    see::{
        flip::color,
        scan::{Scan, bare},
    },
};
use anyhow::Result;

/// So viele Bilder werden verglichen
const FRAMES: usize = 8;
const CELL: u32 = 16;
/// Anteil des Bildes, ab dem ein unruhiger Fleck stört
const LEAST: f32 = 0.002;

/// Zusammenhängende Felder: Anzahl und Rechteck in Feldern
pub struct Region {
    pub n: u32,
    pub rect: [u32; 4],
}
impl Region {
    /// Rechteck in Bildpunkten, wenn ein Feld `cell` Punkte breit ist
    pub fn pixels(&self, cell: u32, s: &Scan) -> [u32; 4] {
        let [a, b, c, d] = self.rect;
        [a * cell, b * cell, ((c + 1) * cell).min(s.seen.w) - 1, ((d + 1) * cell).min(s.seen.h) - 1]
    }
}
/// Größte zuerst
pub fn regions(on: &[bool], w: u32) -> Vec<Region> {
    let (mut left, mut out) = (on.to_vec(), vec![]);
    let h = on.len() as u32 / w;
    for i in 0..on.len() {
        if !left[i] {
            continue;
        }
        left[i] = false;
        let (mut open, mut r) = (vec![i as u32], Region { n: 0, rect: [w, h, 0, 0] });
        while let Some(k) = open.pop() {
            let (x, y) = (k % w, k / w);
            r.n += 1;
            r.rect = [r.rect[0].min(x), r.rect[1].min(y), r.rect[2].max(x), r.rect[3].max(y)];
            let near = [
                (x > 0).then(|| k - 1),
                (x + 1 < w).then(|| k + 1),
                (y > 0).then(|| k - w),
                (y + 1 < h).then(|| k + w),
            ];
            for n in near.into_iter().flatten() {
                if std::mem::take(&mut left[n as usize]) {
                    open.push(n);
                }
            }
        }
        out.push(r);
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.n));
    out
}

/// Bilder desselben Moments nacheinander, nachdem `Scan` ihn hat zur Ruhe kommen lassen
pub fn frames(e: &mut Engine, eye: &Eye) -> Result<Vec<Img>> {
    bare(e, |e| (0..FRAMES).map(|_| e.settle(eye, 1, false)).collect())
}
pub fn noise(g: &Ground, s: &Scan, frames: &[Img]) -> Vec<Finding> {
    let Some(first) = frames.first() else { return vec![] };
    let light = |i: &Img, k: usize| {
        let p = &i.px[k * 4..];
        color::lab([0, 1, 2].map(|c| color::linear(p[c] as f32 / 255.0)))[0]
    };
    let [w, h] = [first.w.div_ceil(CELL), first.h.div_ceil(CELL)];
    // Je Feld: mittlere Schwankung und größter Sprung des ganzen Feldes von Bild zu Bild
    let mut rough = vec![0.0f32; (w * h) as usize];
    let mut jump = vec![0.0f32; (w * h) as usize];
    for c in 0..(w * h) as usize {
        let (cx, cy) = (c as u32 % w * CELL, c as u32 / w * CELL);
        let (mut n, mut means) = (0.0f32, [0.0f32; FRAMES]);
        for y in (cy..(cy + CELL).min(first.h)).step_by(2) {
            for x in (cx..(cx + CELL).min(first.w)).step_by(2) {
                let v: Vec<f32> = frames.iter().map(|f| light(f, (y * first.w + x) as usize)).collect();
                let m = v.iter().sum::<f32>() / v.len() as f32;
                rough[c] += (v.iter().map(|a| (a - m) * (a - m)).sum::<f32>() / v.len() as f32).sqrt();
                means.iter_mut().zip(&v).for_each(|(a, b)| *a += b);
                n += 1.0;
            }
        }
        rough[c] /= n;
        jump[c] = means.windows(2).map(|p| (p[1] - p[0]).abs() / n).fold(0.0, f32::max);
    }
    let mut out = vec![];
    let kinds: [(&str, &[f32], f32, &str, &str); 2] = [
        (
            "flicker",
            &jump,
            2.0,
            "jumps in brightness",
            "look for surfaces in the same plane, tiny bright lamps, or thin bright parts",
        ),
        (
            "noise",
            &rough,
            1.6,
            "stays noisy",
            "make small bright lamps larger, or lower rough glow and very smooth metal there",
        ),
    ];
    for (kind, field, most, word, fix) in kinds {
        let on: Vec<bool> = field.iter().map(|v| *v > most).collect();
        for r in regions(&on, w).into_iter().filter(|r| r.n as f32 > on.len() as f32 * LEAST).take(4) {
            let (x, y) = ((r.rect[0] + r.rect[2] + 1) * CELL / 2, (r.rect[1] + r.rect[3] + 1) * CELL / 2);
            let peak = field.iter().enumerate().filter(|(i, _)| inside(*i as u32, w, r.rect)).map(|v| *v.1);
            let peak = peak.fold(0.0, f32::max);
            let share = r.n as f32 / on.len() as f32 * 100.0;
            let text = format!("{share:.1} % of the picture {word} although nothing moves");
            let rect = to_seen(r.rect, first, s);
            // Wem gehört die Mitte?
            let (sx, sy) = (x.min(first.w - 1) * s.seen.w / first.w, y.min(first.h - 1) * s.seen.h / first.h);
            let f = match g.w.get(s.owner_at(sx, sy)) {
                Some(e) => Finding::new(kind, e, peak, most, text),
                None => Finding::whole(kind, peak, most, text),
            };
            out.push(f.seen(rect).fix(fix.into()));
        }
    }
    out
}
fn inside(i: u32, w: u32, r: [u32; 4]) -> bool {
    let (x, y) = (i % w, i / w);
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}
fn to_seen(r: [u32; 4], i: &Img, s: &Scan) -> [u32; 4] {
    let x = |v: u32| (v * CELL * s.seen.w / i.w).min(s.seen.w - 1);
    let y = |v: u32| (v * CELL * s.seen.h / i.h).min(s.seen.h - 1);
    [x(r[0]), y(r[1]), x(r[2] + 1), y(r[3] + 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connected_cells_form_one_region() {
        let map = "##..\n.#.#\n...#";
        let on: Vec<bool> = map.chars().filter(|c| *c != '\n').map(|c| c == '#').collect();
        let r = regions(&on, 4);
        assert_eq!((r.len(), r[0].n, r[0].rect, r[1].rect), (2, 3, [0, 0, 1, 1], [3, 1, 3, 2]));
    }
}
