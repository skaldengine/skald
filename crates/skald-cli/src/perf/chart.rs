//! Verlauf der Messungen als Bild: ein kleines Feld je Szene und Umstand, alle Felder mit eigener Höhe.
use crate::tools::motions::canvas::{Canvas, Color};
use anyhow::Result;
use skald_work::Entry;
use std::{collections::BTreeMap, path::Path};

const PAPER: Color = [252, 252, 251];
const GRID: Color = [225, 224, 220];
const INK: Color = [40, 40, 38];
const PALE: Color = [120, 119, 113];
/// Was gezeichnet wird: Name, Farbe. Höchstens drei Linien je Feld, sonst liest es niemand
const LINES: [(&str, Color); 4] = [
    ("frame_ms", [120, 119, 113]),
    ("gpu_ms", [235, 104, 52]),
    ("step_ms", [42, 120, 214]),
    ("draw_ms", [27, 175, 122]),
];
const W: f32 = 400.0;
const H: f32 = 190.0;
const ACROSS: usize = 3;
/// So viele Messungen zeigt ein Feld, die jüngsten
const SHOWN: usize = 60;

pub fn draw(groups: &BTreeMap<[&str; 3], Vec<&Entry>>, to: &Path) -> Result<()> {
    let n = groups.len().clamp(1, 45);
    let (cols, down) = (n.min(ACROSS), n.div_ceil(ACROSS));
    let mut c = Canvas::new((cols as f32 * W) as u32, (down as f32 * H) as u32, PAPER);
    for (k, (name, all)) in groups.iter().take(n).enumerate() {
        let at = [(k % ACROSS) as f32 * W, (k / ACROSS) as f32 * H];
        field(&mut c, at, name, &all[all.len().saturating_sub(SHOWN)..]);
    }
    c.save(to)
}
fn field(c: &mut Canvas, [x, y]: [f32; 2], [scene, kind, setup]: &[&str; 3], all: &[&Entry]) {
    let short = |s: &str, n: usize| s.chars().take(n).collect::<String>();
    c.text([x + 14.0, y + 12.0], &short(scene, 28), 2, INK);
    c.text([x + 14.0, y + 27.0], &short(&format!("{kind}  {setup}"), 90), 1, PALE);
    let (left, right, top, bottom) = (x + 44.0, x + W - 92.0, y + 44.0, y + H - 16.0);
    let of = |key: &str| all.iter().map(|e| e.got.values.get(key).copied()).collect::<Vec<_>>();
    let lines: Vec<_> =
        LINES.iter().map(|(k, c)| (*k, *c, of(k))).filter(|l| l.2.iter().any(|v| v.is_some())).collect();
    let most = lines.iter().flat_map(|l| l.2.iter().flatten()).fold(0.1f32, |a, b| a.max(*b));
    let step = grid(most);
    let height = (most / step).ceil().max(1.0) * step;
    let up = |v: f32| bottom - v / height * (bottom - top);
    for k in 0..=(height / step).round() as i32 {
        let v = k as f32 * step;
        c.line([left, up(v)], [right, up(v)], 0.1, GRID);
        let text = if step < 1.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        c.text([left - 8.0 - text.len() as f32 * 4.0, up(v) - 2.0], &text, 1, PALE);
    }
    let along =
        |k: usize| right - (all.len() - 1 - k) as f32 * ((right - left) / (all.len() - 1).clamp(8, SHOWN) as f32);
    let mut names: Vec<(f32, String, Color)> = vec![];
    for (name, color, v) in &lines {
        let points: Vec<[f32; 2]> = v.iter().enumerate().filter_map(|(k, v)| Some([along(k), up((*v)?)])).collect();
        points.windows(2).for_each(|p| c.line(p[0], p[1], 0.8, *color));
        if let (Some(p), Some(Some(v))) = (points.last(), v.iter().rev().find(|v| v.is_some())) {
            c.dot(*p, 3.0, *color);
            names.push((p[1], format!("{} {v:.1}", name.trim_end_matches("_ms")), *color));
        }
    }
    // Beschriftung rechts am Ende der Linie, übereinander, wo zwei sich träfen
    names.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut low = top - 9.0;
    for (at, text, color) in names {
        let at = (at - 5.0).max(low + 14.0);
        c.dot([right + 12.0, at + 5.0], 3.0, color);
        c.text([right + 20.0, at], &text, 2, INK);
        low = at;
    }
}
/// Abstand der Linien: eine runde Zahl, zwei bis fünf davon
fn grid(most: f32) -> f32 {
    let ten = 10f32.powf(most.log10().floor());
    [0.2, 0.5, 1.0, 2.0].map(|k| k * ten).into_iter().find(|s| most / s <= 5.0).unwrap_or(ten * 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn few_round_lines() {
        for most in [0.13, 0.9, 1.0, 3.7, 16.6, 48.0, 990.0] {
            let n = (most / grid(most)).ceil();
            assert!((2.0..=5.0).contains(&n), "{most}: {n}");
        }
    }
}
