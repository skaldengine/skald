//! Wege durch die Blöcke: gehen, eine Stufe hinauf, ein Stück hinunter. Ein Netz zum Laufen wie in anderen Szenen wäre
//! nach jedem Spatenstich falsch, die Blöcke selbst sind es nie.
use crate::stand::{Near, Stand};
use glam::IVec3;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

/// Was eine Figur kann, in Blöcken
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gait {
    pub tall: i32,
    pub climb: i32,
    pub drop: i32,
    /// Geht auch durch Wasser
    pub swims: bool,
}
impl Default for Gait {
    fn default() -> Self {
        Self { tall: 2, climb: 1, drop: 3, swims: true }
    }
}
/// Von Füßen zu Füßen, der Anfang steht nicht mit darin. Führt nichts bis ans Ziel, so nah wie möglich heran. `most`: so
/// viele Stellen sieht er sich höchstens an
pub fn way(s: &Stand, from: IVec3, to: IVec3, g: Gait, most: usize) -> Vec<IVec3> {
    let near = s.near();
    let from = land(&near, from, g);
    let left = |p: IVec3| {
        let d = (to - p).abs();
        let (a, b) = (d.x.max(d.z), d.x.min(d.z));
        a * 10 + b * 4 + d.y * 6
    };
    // Die Zahl dahinter hält die Reihenfolge fest, wenn zwei gleich gut sind
    let mut open = BinaryHeap::from([(Reverse(left(from)), Reverse(0u32), from.to_array())]);
    let mut cost: HashMap<IVec3, (i32, IVec3)> = HashMap::from([(from, (0, from))]);
    let (mut best, mut n) = ((left(from), from), 0);
    while let Some((Reverse(all), _, p)) = open.pop() {
        let p = IVec3::from(p);
        let so = cost[&p].0;
        if all > so + left(p) {
            continue;
        }
        if left(p) < best.0 {
            best = (left(p), p);
        }
        if p == to || cost.len() > most {
            break;
        }
        for (q, price) in steps(&near, p, g).into_iter().flatten() {
            let new = so + price;
            if cost.get(&q).is_none_or(|c| new < c.0) {
                cost.insert(q, (new, p));
                n += 1;
                open.push((Reverse(new + left(q)), Reverse(n), q.to_array()));
            }
        }
    }
    let mut out = vec![];
    let mut p = best.1;
    while p != from {
        out.push(p);
        p = cost[&p].1;
    }
    out.reverse();
    out
}
fn free(near: &Near, p: IVec3, tall: i32) -> bool {
    (0..tall).all(|y| !near.is_solid(p + IVec3::Y * y))
}
fn wet(near: &Near, p: IVec3) -> bool {
    near.stand.maker.stock.is_liquid(near.get(p))
}
/// Boden unter einer Figur, die gerade springt oder deren Füße einen Hauch im Boden stecken
fn land(near: &Near, p: IVec3, g: Gait) -> IVec3 {
    let up = if near.is_solid(p) { p + IVec3::Y } else { p };
    let drop = (0..8).find(|d| near.is_solid(up - IVec3::Y * (*d + 1)) || g.swims && wet(near, up - IVec3::Y * *d));
    up - IVec3::Y * drop.unwrap_or(0)
}
/// Wohin es von hier geht, und was es kostet
fn steps(near: &Near, p: IVec3, g: Gait) -> [Option<(IVec3, i32)>; 8] {
    let mut out = [None; 8];
    let flat = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
    let mut level = [false; 4];
    for (k, d) in flat.iter().enumerate() {
        let q = p + *d;
        level[k] = free(near, q, g.tall);
        out[k] = if level[k] { down(near, q, g) } else { up(near, p, q, g) };
    }
    for (k, (a, b)) in [(0, 2), (0, 3), (1, 2), (1, 3)].into_iter().enumerate() {
        let q = p + flat[a] + flat[b];
        // Schräg nur in der Ebene und nie um eine Ecke
        if level[a] && level[b] && free(near, q, g.tall) {
            out[4 + k] = down(near, q, g).filter(|o| o.0.y == p.y).map(|o| (o.0, o.1 + 4));
        }
    }
    out
}
fn down(near: &Near, q: IVec3, g: Gait) -> Option<(IVec3, i32)> {
    for k in 0..=g.drop {
        let r = q - IVec3::Y * k;
        if g.swims && wet(near, r) {
            return Some((r, 30 + k * 5));
        }
        if near.is_solid(r - IVec3::Y) {
            return (!wet(near, r)).then_some((r, 10 + k * 5));
        }
    }
    None
}
fn up(near: &Near, p: IVec3, q: IVec3, g: Gait) -> Option<(IVec3, i32)> {
    (1..=g.climb)
        .find(|k| free(near, q + IVec3::Y * *k, g.tall))
        .filter(|k| free(near, p + IVec3::Y * g.tall, *k))
        .map(|k| (q + IVec3::Y * k, 14 + k * 6))
}
