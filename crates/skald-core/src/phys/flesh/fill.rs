//! Ein Modell mit Zellen füllen: Würfel, die innen liegen oder die Haut berühren, jeder aus fünf Tetraedern. Löcher
//! und Nähte in der Haut stören nicht, gezählt wird, wie oft sie einen Punkt umrundet.
use glam::Vec3;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Filled {
    pub points: Vec<Vec3>,
    pub cells: Vec<[u32; 4]>,
    /// m³ innerhalb der Haut
    pub volume: f32,
    /// Die Haut zeigt mit der Rückseite nach außen
    pub turned: bool,
}
/// Wie oft die Haut `p` umrundet: 0 = draußen, 1 = drinnen, −1 = drinnen und umgestülpt
fn wound(p: Vec3, points: &[Vec3], tris: &[[u32; 3]]) -> f32 {
    let angle = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|k| points[k as usize] - p);
        let (x, y, z) = (a.length(), b.length(), c.length());
        let low = x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y;
        a.dot(b.cross(c)).atan2(low)
    };
    tris.iter().map(angle).sum::<f32>() / std::f32::consts::TAU
}
/// Zusammenhang der Würfel, der größte Brocken bleibt
fn largest(cubes: &BTreeSet<[i32; 3]>) -> BTreeSet<[i32; 3]> {
    let mut best: Vec<[i32; 3]> = vec![];
    let mut seen = BTreeSet::new();
    for s in cubes {
        if !seen.insert(*s) {
            continue;
        }
        let (mut todo, mut own) = (vec![*s], vec![]);
        while let Some(c) = todo.pop() {
            own.push(c);
            for k in 0..6 {
                let mut n = c;
                n[k / 2] += if k % 2 == 0 { 1 } else { -1 };
                if cubes.contains(&n) && seen.insert(n) {
                    todo.push(n);
                }
            }
        }
        if own.len() > best.len() {
            best = own;
        }
    }
    best.into_iter().collect()
}

/// `None`: Die Haut umschließt nichts
pub(super) fn fill(points: &[Vec3], tris: &[[u32; 3]], cell: f32) -> Option<Filled> {
    let (lo, hi) = points.iter().fold((points[0], points[0]), |(l, h), p| (l.min(*p), h.max(*p)));
    // Etwas Luft, damit kein Punkt der Haut genau auf dem Rand liegt
    let (mid, size) = ((lo + hi) * 0.5, (hi - lo).max(Vec3::splat(cell * 0.3)) * 1.02);
    let n = (size / cell).round().max(Vec3::ONE).min(Vec3::splat(60.0));
    let (step, lo, n) = (size / n, mid - size * 0.5, n.to_array().map(|x| x as i32));
    let spots: Vec<[i32; 3]> =
        (0..n[0]).flat_map(|x| (0..n[1]).flat_map(move |y| (0..n[2]).map(move |z| [x, y, z]))).collect();
    let corner = |c: [i32; 3]| lo + step * Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
    let full = |c: &[i32; 3]| {
        let at = |k: usize| corner(*c) + step * (0.25 + 0.5 * Vec3::from([0, 1, 2].map(|b| (k >> b & 1) as f32)));
        let w: [f32; 8] = std::array::from_fn(|k| wound(at(k), points, tris));
        (w.iter().filter(|w| w.abs() > 0.5).count() as f32 / 8.0, w.iter().sum::<f32>())
    };
    let share: Vec<(f32, f32)> = spots.par_iter().map(full).collect();
    let inner = share.iter().map(|s| s.0).sum::<f32>();
    if inner == 0.0 {
        return None;
    }
    let mut cubes: BTreeSet<[i32; 3]> = spots.iter().zip(&share).filter(|s| s.1.0 >= 0.5).map(|s| *s.0).collect();
    // Jede Ecke, Kante und Mitte der Haut muss in einem Würfel sitzen
    let skin = tris.iter().flat_map(|t| {
        let [a, b, c] = t.map(|k| points[k as usize]);
        [a, b, c, (a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5, (a + b + c) / 3.0]
    });
    for p in skin {
        let c = ((p - lo) / step).floor().to_array();
        let c = std::array::from_fn(|k| (c[k] as i32).clamp(0, n[k] - 1));
        cubes.insert(c);
    }
    let mut number: BTreeMap<[i32; 3], u32> = BTreeMap::new();
    let (mut dots, mut cells) = (Vec::<Vec3>::new(), vec![]);
    for c in &largest(&cubes) {
        let v: [u32; 8] = std::array::from_fn(|k| {
            let at = std::array::from_fn(|b| c[b] + (k >> b & 1) as i32);
            *number.entry(at).or_insert_with(|| {
                dots.push(corner(at));
                dots.len() as u32 - 1
            })
        });
        // Abwechselnd geteilt, damit Nachbarn dieselben Diagonalen haben
        let split: [[usize; 4]; 5] = if c.iter().sum::<i32>() % 2 == 0 {
            [[0, 3, 5, 6], [1, 0, 3, 5], [2, 0, 3, 6], [4, 0, 5, 6], [7, 3, 5, 6]]
        } else {
            [[1, 2, 4, 7], [0, 1, 2, 4], [3, 1, 2, 7], [5, 1, 4, 7], [6, 2, 4, 7]]
        };
        cells.extend(split.map(|t| {
            let [a, b, c, d] = t.map(|k| v[k]);
            let at = |k: u32| dots[k as usize];
            let six = (at(b) - at(a)).dot((at(c) - at(a)).cross(at(d) - at(a)));
            if six > 0.0 { [a, b, c, d] } else { [a, c, b, d] }
        }));
    }
    let turned = share.iter().map(|s| s.1).sum::<f32>() < 0.0;
    Some(Filled { points: dots, cells, volume: inner * step.x * step.y * step.z, turned })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Kugel mit einem Loch und einem doppelten Dreieck, wie sie beim Vergröbern entsteht
    fn ball(turned: bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let (n, m) = (24u32, 12u32);
        let at = |i: u32, j: u32| {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, j as f32 / m as f32 * std::f32::consts::PI);
            Vec3::new(a.cos() * b.sin(), b.cos(), -a.sin() * b.sin())
        };
        let p = (0..=m).flat_map(|j| (0..n).map(move |i| at(i, j))).collect();
        let mut t: Vec<[u32; 3]> = vec![];
        for (i, j) in (0..m).flat_map(|j| (0..n).map(move |i| (i, j))) {
            let k = (i + 1) % n;
            let [a, b, c, d] = [j * n + i, (j + 1) * n + i, (j + 1) * n + k, j * n + k];
            t.extend([[a, b, c], [a, c, d]]);
        }
        t.remove(200);
        t.push(t[90]);
        (p, if turned { t.iter().map(|t| [t[0], t[2], t[1]]).collect() } else { t })
    }
    #[test]
    fn a_torn_skin_is_filled_all_the_same() {
        for turned in [false, true] {
            let (p, t) = ball(turned);
            let f = fill(&p, &t, 0.35).unwrap();
            let want = 4.19;
            assert!((f.volume - want).abs() < 0.3, "{} m³", f.volume);
            assert_eq!(f.turned, turned);
            let six = |c: &[u32; 4]| {
                let [a, b, c, d] = c.map(|k| f.points[k as usize]);
                (b - a).dot((c - a).cross(d - a))
            };
            assert!(f.cells.iter().all(|c| six(c) > 0.0), "a cell is inside out");
        }
        assert!(fill(&[Vec3::ZERO, Vec3::X, Vec3::Y], &[[0, 1, 2]], 0.2).is_none());
    }
}
