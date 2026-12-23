//! Wege über Kacheln: von oben gesehen in acht Richtungen, von der Seite zu Fuß mit Fallen und Springen.
use super::{Shape, TileMap};
use glam::Vec2;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Wie jemand vorankommt
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    /// Von oben gesehen
    Free,
    /// Von der Seite: so hoch und so weit springt er, in Kacheln
    Side { up: i32, far: i32 },
}
/// So viele Stellen werden höchstens angesehen
const LIMIT: usize = 60_000;

struct Board<'a> {
    maps: &'a [&'a TileMap],
    w: i32,
    h: i32,
}
impl Board<'_> {
    fn blocked(&self, x: i32, y: i32) -> bool {
        self.maps.iter().any(|m| matches!(m.solid(x, y), Some((s, false)) if s == Shape::Full))
    }
    /// Kann hier jemand stehen? Auf Festem, auf einem durchlässigen Boden oder in einer Schräge
    fn stands(&self, x: i32, y: i32) -> bool {
        let slope = |y| self.maps.iter().any(|m| matches!(m.solid(x, y), Some((Shape::Slope(..), _))));
        !self.blocked(x, y) && (slope(y) || self.maps.iter().any(|m| m.solid(x, y - 1).is_some()))
    }
    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    /// Ist der Bogen frei: hinauf, hinüber, hinunter?
    fn arc(&self, a: (i32, i32), b: (i32, i32), top: i32) -> bool {
        let dir = (b.0 - a.0).signum();
        let column = |x: i32, lo: i32, hi: i32| (lo..=hi).all(|y| !self.blocked(x, y));
        let mut x = a.0;
        let mut row = true;
        while x != b.0 {
            x += dir;
            row &= !self.blocked(x, top);
        }
        row && column(a.0, a.1, top) && column(b.0, b.1, top)
    }
    fn each(&self, walk: Walk, (x, y): (i32, i32), mut put: impl FnMut((i32, i32), f32)) {
        match walk {
            Walk::Free => {
                for (dx, dy) in super::auto::AROUND {
                    let (nx, ny) = (x + dx, y + dy);
                    let cut = dx != 0 && dy != 0 && (self.blocked(x + dx, y) || self.blocked(x, y + dy));
                    if self.inside(nx, ny) && !self.blocked(nx, ny) && !cut {
                        put((nx, ny), if dx != 0 && dy != 0 { 1.414 } else { 1.0 });
                    }
                }
            }
            Walk::Side { up, far } => {
                for dx in [-1, 1] {
                    // Gehen, auch eine Schräge hinauf und hinunter, und über die Kante fallen
                    for dy in [0, 1, -1] {
                        if self.inside(x + dx, y + dy)
                            && self.stands(x + dx, y + dy)
                            && !(dy == 1 && self.blocked(x, y + 1))
                        {
                            put((x + dx, y + dy), 1.0);
                        }
                    }
                    if self.inside(x + dx, y) && !self.blocked(x + dx, y) {
                        let low = (0..y).rev().find(|l| self.stands(x + dx, *l) || self.blocked(x + dx, *l));
                        if let Some(l) = low.filter(|l| self.stands(x + dx, *l)) {
                            put((x + dx, l), 1.0 + (y - l) as f32 * 0.4);
                        }
                    }
                }
                for dy in -3..=up {
                    // Höher heißt kürzer
                    let reach = far - dy.max(0) * far / (up * 2).max(1);
                    for dx in (-reach..=reach).filter(|d| d.abs() > 1 || (dy > 0 && *d != 0) || dy > 1) {
                        let to = (x + dx, y + dy);
                        let top = y + dy.max(0) + i32::from(dy < up);
                        if self.inside(to.0, to.1) && self.stands(to.0, to.1) && self.arc((x, y), to, top) {
                            put(to, (dx.abs() + dy.abs()) as f32 + 1.5);
                        }
                    }
                }
            }
        }
    }
}
/// Weg von `from` nach `to` in Metern, Punkte auf der Unterkante (von der Seite) oder in der Mitte der Kacheln
pub fn way(maps: &[&TileMap], walk: Walk, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
    let m = maps.first()?;
    let b = Board { maps, w: m.w as i32, h: m.h as i32 };
    let up = if walk == Walk::Free { 0.0 } else { 0.1 };
    let (mut a, mut z) = (m.find(from + Vec2::Y * up), m.find(to + Vec2::Y * up));
    if let Walk::Side { .. } = walk {
        // Wer gerade springt, zählt dort, wo er landet
        for p in [&mut a, &mut z] {
            while p.1 > 0 && !b.stands(p.0, p.1) {
                p.1 -= 1;
            }
        }
    }
    if !b.inside(a.0, a.1) || !b.inside(z.0, z.1) || b.blocked(z.0, z.1) {
        return None;
    }
    let slot = |p: (i32, i32)| (p.1 * b.w + p.0) as usize;
    let mut cost = vec![f32::MAX; (b.w * b.h) as usize];
    let mut back = vec![u32::MAX; cost.len()];
    let guess = |p: (i32, i32)| Vec2::new((p.0 - z.0) as f32, (p.1 - z.1) as f32).length() * 0.99;
    let mut open = BinaryHeap::new();
    cost[slot(a)] = 0.0;
    open.push((Reverse((guess(a) * 1024.0) as u32), slot(a) as u32));
    let mut seen = 0;
    while let Some((_, s)) = open.pop() {
        let p = (s as i32 % b.w, s as i32 / b.w);
        if p == z {
            break;
        }
        seen += 1;
        if seen > LIMIT {
            return None;
        }
        let own = cost[s as usize];
        b.each(walk, p, |n, c| {
            let k = slot(n);
            if own + c < cost[k] {
                (cost[k], back[k]) = (own + c, s);
                open.push((Reverse(((own + c + guess(n)) * 1024.0) as u32), k as u32));
            }
        });
    }
    if cost[slot(z)] == f32::MAX {
        return None;
    }
    let mut cells = vec![z];
    while *cells.last().unwrap() != a {
        let s = back[slot(*cells.last().unwrap())] as i32;
        cells.push((s % b.w, s / b.w));
    }
    cells.reverse();
    let low = if walk == Walk::Free { 0.0 } else { m.tile * 0.5 };
    let mut out: Vec<Vec2> = cells.into_iter().map(|c| m.middle(c.0, c.1) - Vec2::Y * low).collect();
    if walk == Walk::Free {
        straighten(&b, m, &mut out);
        *out.last_mut().unwrap() = to;
    }
    Some(out)
}
/// Punkte weglassen, an denen man gerade vorbeigehen kann
fn straighten(b: &Board, m: &TileMap, p: &mut Vec<Vec2>) {
    let free = |a: Vec2, c: Vec2| {
        let n = ((c - a).length() / m.tile * 4.0).ceil().max(1.0);
        let side = (c - a).perp().normalize_or_zero() * m.tile * 0.4;
        (0..=n as i32).all(|i| {
            let q = a.lerp(c, i as f32 / n);
            [q, q + side, q - side].iter().all(|q| {
                let (x, y) = m.find(*q);
                !b.blocked(x, y)
            })
        })
    };
    let mut i = 0;
    while i + 2 < p.len() {
        if free(p[i], p[i + 2]) {
            p.remove(i + 1);
        } else {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Paper, tiles::*};
    use std::sync::Arc;
    fn map(rows: &str) -> TileMap {
        let d: SetDesc = toml::from_str("size = 16\n[tile.rock]\nkey = '#'\nsolid = true").unwrap();
        let set = Arc::new(TileSet::build("a", &d, [Some(Paper::new(16, 16)), None, None]).unwrap());
        TileMap::parse(&MapDesc { rows: rows.into(), ..Default::default() }, set, 16.0).unwrap().0
    }
    #[test]
    fn around_a_wall_from_above() {
        let m = map(".....\n.###.\n.....");
        let p = way(&[&m], Walk::Free, Vec2::new(2.5, 2.5), Vec2::new(2.5, 0.5)).unwrap();
        assert!(p.len() >= 4 && p[0] == Vec2::new(2.5, 2.5), "{p:?}");
        assert!(way(&[&map("..#..\n..#..")], Walk::Free, Vec2::new(0.5, 0.5), Vec2::new(4.5, 0.5)).is_none());
    }
    #[test]
    fn jumps_over_a_gap_but_not_over_a_canyon() {
        let side = Walk::Side { up: 3, far: 4 };
        let m = map("........\n........\n###..###");
        let p = way(&[&m], side, Vec2::new(0.5, 1.0), Vec2::new(7.5, 1.0)).unwrap();
        assert!(p.iter().all(|p| p.y == 1.0) && p.last().unwrap().x == 7.5, "{p:?}");
        let m = map("..............\n..............\n##.........###");
        assert!(way(&[&m], side, Vec2::new(0.5, 1.0), Vec2::new(12.5, 1.0)).is_none());
        // Hinauf auf eine Plattform und wieder hinunter
        let m = map("........\n........\n..##....\n........\n########");
        assert!(way(&[&m], side, Vec2::new(0.5, 1.0), Vec2::new(2.5, 3.0)).is_some());
        assert!(way(&[&m], side, Vec2::new(2.5, 3.0), Vec2::new(7.5, 1.0)).is_some());
    }
}
