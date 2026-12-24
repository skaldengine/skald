//! Zwei aufeinanderfolgende Bilder als Zeitleiste: oben eine Zeile je Thread, darunter eine je Kern.
use crate::tools::motions::canvas::{Canvas, Color};
use anyhow::Result;
use skald_work::lanes::{Lanes, Span, flat, waits};
use std::{collections::BTreeMap, path::Path};

const PAPER: Color = [252, 252, 251];
const GRID: Color = [225, 224, 220];
const INK: Color = [40, 40, 38];
const PALE: Color = [120, 119, 113];
/// Die längsten Abschnitte haben eine eigene Farbe, alle anderen sind grau, und Warten fast wie Papier
const COLORS: [Color; 8] = [
    [42, 120, 214],
    [235, 104, 52],
    [27, 175, 122],
    [237, 161, 0],
    [232, 123, 164],
    [0, 131, 0],
    [74, 58, 167],
    [227, 73, 72],
];
const REST: Color = [160, 159, 153];
const WAITING: Color = [236, 235, 231];
const W: f32 = 1800.0;
const LEFT: f32 = 130.0;
const ROW: f32 = 24.0;
const TOP: f32 = 74.0;
/// So lang ist der Ausschnitt ohne ein ganzes Bild darin (ns)
const USUAL: u64 = 20_000_000;

pub fn draw(l: &Lanes, to: &Path) -> Result<()> {
    let (from, till) = window(l);
    let mut rows: Vec<(String, Vec<Span>)> = vec![];
    for lane in &l.all {
        let near: Vec<Span> = lane.spans.iter().copied().filter(|s| s.to > from && s.from < till).collect();
        if !near.is_empty() {
            rows.push((lane.name.clone(), flat(&near)));
        }
    }
    // Der Thread des Spiels und der des Bildes stehen oben, dann die Helfer
    let rank = |n: &str| ["main", "picture"].iter().position(|k| *k == n).unwrap_or(2);
    rows.sort_by(|a, b| (rank(&a.0), &a.0).cmp(&(rank(&b.0), &b.0)));
    let mut cores: BTreeMap<u16, Vec<Span>> = BTreeMap::new();
    for s in rows.iter().flat_map(|r| &r.1).filter(|s| !waits(s.name)) {
        cores.entry(s.core).or_default().push(*s);
    }
    let names = longest(rows.iter().flat_map(|r| &r.1));
    let height = TOP + ROW * (rows.len() + cores.len() + 3) as f32;
    let mut c = Canvas::new(W as u32, height as u32, PAPER);
    let along = |t: u64| LEFT + (t.clamp(from, till) - from) as f32 / (till - from).max(1) as f32 * (W - LEFT - 14.0);
    legend(&mut c, &names);
    grid(&mut c, till - from, height - ROW, |ns| along(from + ns));
    let mut y = TOP;
    let cores = cores.into_iter().map(|(k, v)| (format!("core {k}"), v));
    let gap = std::iter::once((String::new(), vec![]));
    for (name, spans) in rows.into_iter().chain(gap).chain(cores) {
        c.text([12.0, y + 5.0], &name.chars().take(14).collect::<String>(), 2, INK);
        for s in &spans {
            let (a, b) = (along(s.from), along(s.to));
            let color = match names.iter().position(|n| *n == s.name) {
                _ if waits(s.name) => WAITING,
                Some(k) => COLORS[k],
                None => REST,
            };
            // Auch das kürzeste Stück bleibt zu sehen
            c.rect([a, y], [b.max(a + 1.0), y + ROW - 5.0], color);
            let wide = |k: f32| s.name.len() as f32 * 4.0 * k + 6.0 < b - a;
            let ink = if waits(s.name) { PALE } else { PAPER };
            if wide(2.0) {
                c.text([a + 4.0, y + 5.0], s.name, 2, ink);
            } else if wide(1.0) {
                c.text([a + 3.0, y + 7.0], s.name, 1, ink);
            }
        }
        y += ROW;
    }
    c.save(to)
}
/// Zwei Bilder hintereinander, das erste so lang wie die meisten
fn window(l: &Lanes) -> (u64, u64) {
    let frames = |v: &[Span]| v.iter().copied().filter(|s| s.name == "frame").collect::<Vec<_>>();
    let mut all = l.all.iter().map(|l| frames(&l.spans)).max_by_key(Vec::len).unwrap_or_default();
    all.sort_by_key(|s| s.from);
    let mut long: Vec<_> = all.windows(2).map(|p| (p[1].to - p[0].from, p[0].from, p[1].to)).collect();
    long.sort();
    match long.get(long.len() / 2) {
        Some((_, from, to)) => (*from, *to),
        None => (l.from, l.to.min(l.from + USUAL)),
    }
}
/// Die Abschnitte mit eigener Farbe
fn longest<'a>(all: impl Iterator<Item = &'a Span>) -> Vec<&'static str> {
    let mut sum: BTreeMap<&'static str, u64> = BTreeMap::new();
    for s in all.filter(|s| !waits(s.name)) {
        *sum.entry(s.name).or_default() += s.to - s.from;
    }
    let mut v: Vec<_> = sum.into_iter().collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.1));
    v.into_iter().take(COLORS.len()).map(|s| s.0).collect()
}
fn legend(c: &mut Canvas, names: &[&str]) {
    let known = names.iter().copied().zip(COLORS);
    let mut x = 12.0;
    for (name, color) in known.chain([("other", REST), ("waiting", WAITING)]) {
        c.rect([x, 12.0], [x + 12.0, 24.0], color);
        c.text([x + 18.0, 13.0], name, 2, INK);
        x += name.len() as f32 * 8.0 + 38.0;
    }
}
/// Senkrechte Linien im Abstand einer runden Zahl von Millisekunden
fn grid(c: &mut Canvas, long: u64, bottom: f32, along: impl Fn(u64) -> f32) {
    let ms = long as f32 * 1e-6;
    let step = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0].into_iter().find(|s| ms / s <= 16.0).unwrap_or(100.0);
    for k in 0..=(ms / step) as u64 {
        let v = k as f32 * step;
        let x = along((v as f64 * 1e6) as u64);
        c.line([x, TOP - 8.0], [x, bottom], 0.1, GRID);
        let text = if step < 1.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        c.text([x - text.len() as f32 * 4.0, TOP - 24.0], &text, 2, PALE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_work::lanes::Lane;
    #[test]
    fn two_usual_frames_are_shown() {
        let ms = 1_000_000;
        let span = |name, from: u64, to: u64| Span { name, from: from * ms, to: to * ms, core: 0 };
        let long = [(0, 40), (40, 50), (50, 60), (60, 70), (70, 80)];
        let main = Lane { name: "main".into(), spans: long.map(|(a, b)| span("frame", a, b)).to_vec() };
        let l = Lanes { from: 0, to: 90 * ms, all: vec![main], burned: 0 };
        assert_eq!(window(&l).1 - window(&l).0, 20 * ms);
        let none = Lanes { all: vec![], ..l };
        assert_eq!(window(&none), (0, USUAL));
    }
    #[test]
    fn waiting_has_no_color_of_its_own() {
        let v = [("wait for the card", 9), ("table", 5), ("step", 7)];
        let v = v.map(|(name, to)| Span { name, from: 0, to, core: 0 });
        assert_eq!(longest(v.iter()), ["step", "table"]);
    }
}
