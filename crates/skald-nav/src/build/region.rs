//! Zellen zu Flächen verbinden, die sich nirgends selbst überdecken oder von oben gesehen berühren: So lässt sich jede
//! flach ausbreiten, und keine Ecke gehört zu zwei Stockwerken.
use super::{
    Frame,
    floor::{Floor, NO, WAYS},
};

/// Kleinere Flächen ohne Anschluss an eine andere Kachel sind nur Krümel, in m²
const CRUMB: f32 = 0.35;
/// So viel Höhe zwischen zwei Zellen nebeneinander ist ein anderes Stockwerk, in m
const FLOOR: f32 = 0.8;

/// Nummeriert die Flächen ab 1 und gibt ihre Zahl zurück. Zellen im Rand gehören zu keiner.
pub(super) fn split(fl: &mut Floor, f: &Frame) -> u16 {
    let w = f.w;
    let inside = |k: usize| {
        let (x, z) = (k % w, k / w);
        (f.rim..w - f.rim).contains(&x) && (f.rim..w - f.rim).contains(&z)
    };
    let mut col = vec![0u32; fl.cells.len()];
    for k in 0..w * w {
        fl.column(k).for_each(|i| col[i] = k as u32);
    }
    let least = (CRUMB / f.cell / f.cell) as usize;
    // Fläche, die in dieser Säule zuletzt eine Zelle bekam, und deren Höhe
    let mut taken = vec![(0u32, 0.0f32); w * w];
    let (mut n, mut stamp) = (0u16, 0u32);
    let mut list: Vec<u32> = vec![];
    for first in 0..fl.cells.len() {
        let area = fl.cells[first].area;
        if area == 0 || fl.cells[first].region != 0 || !inside(col[first] as usize) || n == u16::MAX - 1 {
            continue;
        }
        n += 1;
        stamp += 1;
        list.clear();
        list.push(first as u32);
        fl.cells[first].region = n;
        taken[col[first] as usize] = (stamp, fl.cells[first].y);
        let (mut at, mut open) = (0, false);
        while let Some(&i) = list.get(at) {
            at += 1;
            for d in 0..WAYS.len() {
                let m = fl.cells[i as usize].next[d];
                if m == NO || fl.cells[m as usize].area == 0 {
                    continue;
                }
                let (c, k) = (fl.cells[m as usize], col[m as usize] as usize);
                if !inside(k) {
                    open = true;
                    continue;
                }
                open |= c.region != 0 && c.region != n || c.area != area;
                // Der Rand hält `k` von den Kanten der Karte fern
                let apart = |o: usize| taken[o].0 == stamp && (o == k || (taken[o].1 - c.y).abs() > FLOOR);
                let mut around = [k - w - 1, k - 1, k + w - 1].into_iter().flat_map(|o| o..o + 3);
                if c.region == 0 && c.area == area && !around.any(apart) {
                    taken[k] = (stamp, c.y);
                    fl.cells[m as usize].region = n;
                    list.push(m);
                }
            }
        }
        if !open && list.len() < least {
            list.iter().for_each(|i| (fl.cells[*i as usize].area, fl.cells[*i as usize].region) = (0, 0));
            n -= 1;
        }
    }
    n
}
