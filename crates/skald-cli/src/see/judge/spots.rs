//! Zusammenhängende Stellen finden, an denen sich zwei Bilder unterscheiden.
use super::{CELL, Cause, SEEN};

/// So viele Stellen nennt ein Bericht
const MOST: usize = 3;

pub struct Spot {
    /// Links, oben, Breite, Höhe in Bildpunkten
    pub rect: [u32; 4],
    /// Lage in Worten
    pub at: String,
    /// Mittlerer FLIP-Wert der auffälligen Felder
    pub flip: f32,
    /// Anteil am Bild
    pub share: f32,
    pub cause: Cause,
}
/// `cells`: mittlerer FLIP-Wert je Feld, `w`: Felder je Zeile, `size`: Bild in Punkten
pub fn find(cells: &[f32], w: usize, size: [u32; 2]) -> Vec<Spot> {
    // Hat sich fast alles etwas geändert, zählt, was darüber hinausragt: eine verschobene Kiste in neuem Licht
    let mut sorted = cells.to_vec();
    sorted.sort_by(f32::total_cmp);
    let common = sorted.get(cells.len() / 2).map_or(0.0, |m| m * 1.6);
    let least = if common > SEEN && sorted.last().is_some_and(|m| *m > common) { common } else { SEEN };
    let mut left: Vec<bool> = cells.iter().map(|v| *v > least).collect();
    let mut all: Vec<(f32, Vec<usize>)> = vec![];
    for i in 0..cells.len() {
        if left[i] {
            let g = grow(&mut left, i, w);
            all.push((g.iter().map(|i| cells[*i]).sum(), g));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.truncate(MOST);
    all.into_iter().map(|(sum, g)| spot(sum, &g, w, cells.len(), size)).collect()
}
/// Alles, was mit `i` zusammenhängt. Eine Lücke von einem Feld trennt nicht.
fn grow(left: &mut [bool], i: usize, w: usize) -> Vec<usize> {
    let h = left.len() / w;
    let (mut open, mut out) = (vec![i], vec![]);
    left[i] = false;
    while let Some(i) = open.pop() {
        out.push(i);
        let (x, y) = (i % w, i / w);
        for y in y.saturating_sub(2)..(y + 3).min(h) {
            for x in x.saturating_sub(2)..(x + 3).min(w) {
                if std::mem::take(&mut left[y * w + x]) {
                    open.push(y * w + x);
                }
            }
        }
    }
    out
}
fn spot(sum: f32, g: &[usize], w: usize, n: usize, size: [u32; 2]) -> Spot {
    let (mut lo, mut hi) = ([usize::MAX; 2], [0; 2]);
    for i in g {
        for (k, v) in [i % w, i / w].into_iter().enumerate() {
            (lo[k], hi[k]) = (lo[k].min(v), hi[k].max(v + 1));
        }
    }
    let rect = [lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]].map(|v| (v * CELL) as u32);
    let mid = [rect[0] + rect[2] / 2, rect[1] + rect[3] / 2].map(|v| v as f32);
    Spot {
        rect,
        at: place(mid[0] / size[0] as f32, mid[1] / size[1] as f32),
        flip: sum / g.len() as f32,
        share: g.len() as f32 / n as f32,
        cause: Cause::Content,
    }
}
/// Stelle im Bild in Worten, `x` und `y` von 0 bis 1
pub fn place(x: f32, y: f32) -> String {
    let pick = |v: f32, n: [&'static str; 3]| n[((v * 3.0) as usize).min(2)];
    match (pick(x, ["left", "middle", "right"]), pick(y, ["top", "middle", "bottom"])) {
        ("middle", "middle") => "middle".into(),
        (a, b) => format!("{a}, {b}"),
    }
}
