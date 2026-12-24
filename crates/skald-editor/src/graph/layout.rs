//! Kästen in Spalten stellen: Jeder steht rechts von allen, die zu ihm führen, und möglichst auf deren Höhe.
use super::Edge;
use egui::{Pos2, Vec2, pos2};

const ACROSS: f32 = 90.0;
const DOWN: f32 = 26.0;

pub fn place(size: &[Vec2], edges: &[Edge]) -> Vec<Pos2> {
    let n = size.len();
    let ways = forward(n, edges);
    let col = columns(n, &ways);
    let last = col.iter().copied().max().unwrap_or(0);
    let mut order: Vec<Vec<usize>> = (0..=last).map(|c| (0..n).filter(|i| col[*i] == c).collect()).collect();
    let mut y = vec![0.0; n];
    for c in &order {
        stack(c, size, &mut y, |_| None);
    }
    // Ein paar Mal hin und her: Jeder rückt auf die mittlere Höhe seiner Nachbarn
    for round in 0..8 {
        let down = round % 2 == 0;
        let cols: Vec<usize> = if down { (0..=last).collect() } else { (0..=last).rev().collect() };
        for c in cols {
            let mean = |i: usize, y: &[f32]| {
                let next = ways.iter().filter_map(|&(a, b)| match down {
                    true if b == i => Some(a),
                    false if a == i => Some(b),
                    _ => None,
                });
                let (sum, k) = next.fold((0.0, 0), |s, o| (s.0 + y[o] + size[o].y / 2.0, s.1 + 1));
                (k > 0).then(|| sum / k as f32)
            };
            let want: Vec<Option<f32>> = (0..n).map(|i| mean(i, &y)).collect();
            let mid = |i: usize| want[i].unwrap_or(y[i] + size[i].y / 2.0);
            order[c].sort_by(|a, b| mid(*a).total_cmp(&mid(*b)));
            stack(&order[c], size, &mut y, |i| want[i]);
        }
    }
    let width = size.iter().map(|s| s.x).fold(0.0, f32::max) + ACROSS;
    (0..n).map(|i| pos2(col[i] as f32 * width, y[i])).collect()
}
/// Untereinander ohne Überschneidung, jeder so nah wie möglich an seiner Wunschhöhe
fn stack(col: &[usize], size: &[Vec2], y: &mut [f32], want: impl Fn(usize) -> Option<f32>) {
    let top = |i: usize, y: &[f32]| want(i).map_or(y[i], |m| m - size[i].y / 2.0);
    let wish: Vec<f32> = col.iter().map(|i| top(*i, y)).collect();
    let mut low = f32::MIN;
    for (k, i) in col.iter().enumerate() {
        y[*i] = wish[k].max(low);
        low = y[*i] + size[*i].y + DOWN;
    }
    // Was dabei nach unten gedrängt wurde, verteilt sich auf alle
    let off: f32 = col.iter().zip(&wish).map(|(i, w)| y[*i] - w).sum::<f32>() / col.len().max(1) as f32;
    col.iter().for_each(|i| y[*i] -= off);
}
/// Linien ohne die, die im Kreis zurückführen
fn forward(n: usize, edges: &[Edge]) -> Vec<(usize, usize)> {
    let mut next: Vec<Vec<usize>> = vec![vec![]; n];
    for e in edges.iter().filter(|e| e.from != e.to) {
        if !next[e.from].contains(&e.to) {
            next[e.from].push(e.to);
        }
    }
    let mut out = vec![];
    // 0 neu, 1 auf dem Weg hierher, 2 fertig
    let mut state = vec![0u8; n];
    let entered = |i: usize| next.iter().any(|v| v.contains(&i));
    let mut roots: Vec<usize> = (0..n).filter(|i| !entered(*i)).collect();
    roots.extend(0..n);
    for r in roots {
        let mut way = if state[r] == 0 { vec![(r, 0)] } else { continue };
        state[r] = 1;
        while let Some((i, k)) = way.last_mut() {
            let i = *i;
            let Some(&to) = next[i].get(*k) else {
                state[i] = 2;
                way.pop();
                continue;
            };
            *k += 1;
            if state[to] != 1 {
                out.push((i, to));
            }
            if state[to] == 0 {
                state[to] = 1;
                way.push((to, 0));
            }
        }
    }
    out
}
/// Längster Weg bis hierher
fn columns(n: usize, ways: &[(usize, usize)]) -> Vec<usize> {
    let mut col = vec![0; n];
    for _ in 0..n {
        let mut moved = false;
        for &(a, b) in ways {
            if col[b] <= col[a] {
                col[b] = col[a] + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    col
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Rect, vec2};
    fn way(from: usize, to: usize) -> Edge {
        Edge { from, to, row: None, into: None, maybe: false }
    }
    #[test]
    fn nothing_overlaps_and_all_goes_right() {
        // Anfang, drei Antworten, zurück im Kreis, ein Ende
        let e = [way(0, 1), way(1, 2), way(1, 3), way(1, 4), way(2, 1), way(3, 1), way(4, 5), way(5, 5)];
        let size: Vec<_> = (0..6).map(|i| vec2(230.0, 40.0 + i as f32 * 30.0)).collect();
        let p = place(&size, &e);
        assert!(p[0].x < p[1].x && p[1].x < p[2].x && p[2].x == p[3].x && p[4].x < p[5].x, "{p:?}");
        let r: Vec<_> = p.iter().zip(&size).map(|(p, s)| Rect::from_min_size(*p, *s).shrink(1.0)).collect();
        for i in 0..6 {
            (0..i).for_each(|k| assert!(!r[i].intersects(r[k]), "{i} {k} {p:?}"));
        }
    }
    #[test]
    fn a_ring_without_a_start_still_stands() {
        let p = place(&[vec2(10.0, 10.0); 3], &[way(0, 1), way(1, 2), way(2, 0)]);
        assert!(p[0].x < p[1].x && p[1].x < p[2].x && p.iter().all(|p| p.y.is_finite()));
        assert!(place(&[], &[]).is_empty());
    }
}
