//! Beim Bewegen an den Nachbarn einrasten: bündig, Mitte auf Mitte oder Seite an Seite, wie Bausteine.
use crate::{
    arrange::{Bounds, bounds},
    editor::Cx,
    theme,
    viewport::{Proj, shapes::Wire},
};
use egui::{Painter, Stroke};
use glam::Vec3;
use skald_edit::Item;
use std::collections::HashSet;

/// Nur Nachbarn im Umkreis, in Metern der Welt, und davon die nächsten: Von jedem zählen die echten Dreiecke
const FAR: f32 = 25.0;
const MOST: usize = 40;
/// So nah kommt eine Kante auf dem Bildschirm, dann zieht sie an, in Punkten
pub const PULL: f32 = 9.0;

pub struct Sides {
    own: Bounds,
    near: Vec<Bounds>,
    /// Woran es gerade liegt: Achse, Höhe darauf, Nachbar
    hits: Vec<(usize, f32, usize)>,
    /// So weit ist es gerade verschoben
    shift: Vec3,
}
impl Sides {
    /// `copy`: Das Vorbild bleibt stehen und ist selbst ein Nachbar
    pub fn around(cx: &Cx, items: &[Item], own: &HashSet<u32>, copy: bool) -> Option<Self> {
        let all: Vec<Bounds> = items.iter().filter_map(|i| bounds(cx, *i)).collect();
        let mine = Bounds::of(all.iter().flat_map(|b| [b.lo, b.hi]))?;
        let mut near: Vec<(f32, Item)> = vec![];
        {
            let l = cx.live.as_ref()?;
            let w = l.game.world.borrow();
            let at = cx.ed.look.frame.out(mine.mid());
            for (i, ids) in &cx.ed.docs.map.of {
                if ids.iter().any(|id| own.contains(id)) || cx.ed.select.hidden.contains(&i.thing) {
                    continue;
                }
                let parts = ids.iter().filter_map(|id| w.get(*id)).filter(|e| e.visible && e.char.is_none());
                let far = parts.map(|e| {
                    let r = l.a.models.get(&e.model).map_or(0.0, |m| m.radius * e.scale.abs().max_element());
                    e.pos.distance(at) - r
                });
                let far = far.fold(f32::INFINITY, f32::min);
                if far < FAR {
                    near.push((far, *i));
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST);
        let mut near: Vec<Bounds> = near.into_iter().filter_map(|n| bounds(cx, n.1)).collect();
        if copy {
            near.push(mine);
        }
        Some(Self { own: mine, near, hits: vec![], shift: Vec3::ZERO })
    }
    /// Verschiebung je Achse, die an einem Nachbarn liegt, `None`: keiner nah genug. `reach`: in denselben Metern
    pub fn pull(&mut self, shift: Vec3, free: [bool; 3], reach: f32) -> [Option<f32>; 3] {
        self.hits.clear();
        self.shift = shift;
        let out = [0, 1, 2].map(|k| {
            let (by, at, n) = self.nearest(shift, k, reach).filter(|_| free[k])?;
            self.hits.push((k, at, n));
            Some(shift[k] + by)
        });
        for (k, v) in out.iter().enumerate() {
            self.shift[k] = v.unwrap_or(shift[k]);
        }
        out
    }
    /// Zahlen, die nicht vom Nachbarn kommen, etwa vom Raster
    pub fn settle(&mut self, shift: Vec3) {
        self.shift = shift;
    }
    pub fn clear(&mut self) {
        self.hits.clear();
    }
    fn nearest(&self, shift: Vec3, k: usize, reach: f32) -> Option<(f32, f32, usize)> {
        let edges = |b: &Bounds, by: f32| [b.lo[k] + by, b.mid()[k] + by, b.hi[k] + by];
        let mine = edges(&self.own, shift[k]);
        let mut best: Option<(f32, (f32, f32, usize))> = None;
        for (n, b) in self.near.iter().enumerate() {
            // Von zwei gleich guten der, der näher steht
            let far = apart(&self.own, shift, b) * reach * 0.02;
            for (i, m) in mine.iter().enumerate() {
                for (j, to) in edges(b, 0.0).into_iter().enumerate() {
                    let by = to - m;
                    // Eine Mitte liegt nur auf einer Mitte
                    if (i == 1) != (j == 1) || by.abs() > reach {
                        continue;
                    }
                    let rank = by.abs() + far;
                    if best.is_none_or(|b| rank < b.0) {
                        best = Some((rank, (by, to, n)));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Die Seite des Nachbarn, an der es liegt, und eine Linie dorthin
    pub fn draw(&self, g: &Painter, p: &Proj) {
        for (k, at, n) in &self.hits {
            let (b, wire) = (&self.near[*n], Wire { g, p, stroke: Stroke::new(1.4, theme::AXES[*k]) });
            let on = |v: Vec3| {
                let mut v = v;
                v[*k] = *at;
                v
            };
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let corner = |a: f32, c: f32| {
                let mut v = on(b.lo);
                (v[i], v[j]) = (a, c);
                v
            };
            let ring = [
                corner(b.lo[i], b.lo[j]),
                corner(b.hi[i], b.lo[j]),
                corner(b.hi[i], b.hi[j]),
                corner(b.lo[i], b.hi[j]),
            ];
            (0..4).for_each(|e| wire.line(ring[e], ring[(e + 1) % 4]));
            wire.line(on(b.mid()), on(self.own.mid() + self.shift));
        }
    }
}
/// Lücke zwischen beiden
fn apart(a: &Bounds, by: Vec3, b: &Bounds) -> f32 {
    (b.lo - a.hi - by).max(a.lo + by - b.hi).max(Vec3::ZERO).length()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_block_joins_its_neighbour() {
        let b = |x: f32| Bounds { lo: Vec3::new(x, 0.0, 0.0), hi: Vec3::new(x + 2.0, 1.0, 1.0) };
        let mut s = Sides { own: b(0.0), near: vec![b(5.0)], hits: vec![], shift: Vec3::ZERO };
        // Rechts an links: 2 + 2.95 liegt fast bei 5
        let to = s.pull(Vec3::new(2.95, 0.4, 0.03), [true, true, true], 0.1);
        assert_eq!(to.map(|v| v.map(|v| (v * 100.0).round())), [Some(300.0), None, Some(0.0)]);
        assert_eq!(s.pull(Vec3::X * 2.95, [false, true, false], 0.1)[0], None);
        assert_eq!(s.pull(Vec3::X * 1.0, [true, false, false], 0.1)[0], None);
        assert_eq!(apart(&b(0.0), Vec3::X, &b(5.0)), 2.0);
    }
}
