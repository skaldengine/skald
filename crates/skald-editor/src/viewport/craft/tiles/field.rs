//! Wo die Zellen einer Karte in der Welt liegen, ob Quadrate, Rauten oder Sechsecke.
use super::{
    grid::{area, line},
    ink::{Tip, low},
};
use glam::{Vec2, Vec3};
use skald_core::scene::flat2d::tiles::{Grid as Net, GridKind};
use std::collections::HashSet;

/// So viele Zellen zeichnet der Rahmen einzeln
const MOST: usize = 600;

#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// Raster in Metern
    pub net: Net,
    /// Linke untere Ecke
    pub base: Vec2,
    /// Spalten und Reihen
    pub size: [i32; 2],
}
impl Field {
    /// Dieselbe Karte, im Bild woanders
    pub fn shifted(self, by: Vec2) -> Self {
        Self { base: self.base + by, ..self }
    }
    pub fn find(&self, q: Vec2) -> (i32, i32) {
        self.net.find(q - self.base, self.size)
    }
    pub fn middle(&self, (x, y): (i32, i32)) -> Vec2 {
        self.base + self.net.middle(x, y, self.size)
    }
    /// Breite und Höhe in Metern
    pub fn extent(&self) -> Vec2 {
        self.net.extent(self.size)
    }
    /// Alle Zellen von hier nach dort, damit schnelles Ziehen keine Lücken lässt
    pub fn way(&self, a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
        if self.net.is_square() {
            return line(a, b);
        }
        let (from, to) = (self.middle(a), self.middle(b));
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1) * 4;
        let mut all: Vec<_> = (0..=n).map(|i| self.find(from.lerp(to, i as f32 / n as f32))).collect();
        all.dedup();
        all
    }
    /// Was ein Pinsel auf diesem Weg trifft, jede Zelle einmal
    pub fn trail(&self, a: (i32, i32), b: (i32, i32), tip: Tip) -> Vec<(i32, i32)> {
        let mut seen = HashSet::new();
        self.way(a, b).into_iter().flat_map(|c| self.blot(c, tip)).filter(|c| seen.insert(*c)).collect()
    }
    fn blot(&self, c: (i32, i32), tip: Tip) -> Vec<(i32, i32)> {
        let ([w, h], lo) = (tip.size, low(c, tip.size));
        if tip.piece || matches!(self.net.kind, GridKind::Square | GridKind::Iso) {
            return area(lo, (lo.0 + w - 1, lo.1 + h - 1));
        }
        // Mit jeder Stufe kommt ein Ring von Nachbarn dazu
        let step = if self.net.kind.is_hex() { 1.0 } else { 0.75 };
        let (m, r) = (self.middle(c), (w - 1) as f32 * step + 0.02);
        let near = |o: &(i32, i32)| ((self.middle(*o) - m) / self.net.cell).length() <= r;
        area((c.0 - w, c.1 - w * 2), (c.0 + w, c.1 + w * 2)).into_iter().filter(near).collect()
    }
    /// Neue linke untere Ecke, wenn links und unten so viele Zellen dazukamen und die Karte jetzt `size` groß ist: Was
    /// schon da war, bleibt liegen
    pub fn corner(&self, grown: (i32, i32), size: [i32; 2]) -> Vec2 {
        self.middle((0, 0)) - self.net.middle(grown.0, grown.1, size)
    }
    /// Umriss einer Zelle
    pub fn ring(&self, c: (i32, i32)) -> Vec<Vec3> {
        let m = self.middle(c);
        closed(self.net.outline().into_iter().map(|o| m + o))
    }
    /// Umriss dessen, was zwischen zwei Ecken gemalt würde
    pub fn marks(&self, a: (i32, i32), b: (i32, i32)) -> Vec<Vec<Vec3>> {
        if !self.net.is_square() {
            return area(a, b).into_iter().take(MOST).map(|c| self.ring(c)).collect();
        }
        let lo = Vec2::new(a.0.min(b.0) as f32, a.1.min(b.1) as f32) * self.net.cell;
        let hi = Vec2::new(a.0.max(b.0) as f32 + 1.0, a.1.max(b.1) as f32 + 1.0) * self.net.cell;
        vec![rect(self.base + lo, self.base + hi)]
    }
    /// Rand der ganzen Karte
    pub fn rim(&self) -> Vec<Vec3> {
        let ([w, h], half) = (self.size, self.net.cell * 0.5);
        if self.net.kind != GridKind::Iso {
            return rect(self.base, self.base + self.extent());
        }
        let ends = [((0, 0), -Vec2::X), ((w - 1, 0), -Vec2::Y), ((w - 1, h - 1), Vec2::X), ((0, h - 1), Vec2::Y)];
        closed(ends.into_iter().map(|(c, to)| self.middle(c) + to * half))
    }
    /// Zellen der Karte in diesem Ausschnitt: von, bis, ohne das Ende
    pub fn seen(&self, lo: Vec2, hi: Vec2) -> [i32; 4] {
        // Bei Rauten liegen die äußersten Zellen in den anderen beiden Ecken
        let all = [lo, hi, Vec2::new(lo.x, hi.y), Vec2::new(hi.x, lo.y)].map(|q| self.find(q));
        let (xs, ys) = (all.map(|c| c.0), all.map(|c| c.1));
        let from = |v: [i32; 4]| (v.into_iter().min().unwrap_or(0) - 1).max(0);
        let to = |v: [i32; 4], end: i32| (v.into_iter().max().unwrap_or(0) + 2).min(end);
        [from(xs), from(ys), to(xs, self.size[0]), to(ys, self.size[1])]
    }
}
fn closed(all: impl Iterator<Item = Vec2>) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = all.map(|q| q.extend(0.0)).collect();
    out.extend(out.first().copied());
    out
}
fn rect(lo: Vec2, hi: Vec2) -> Vec<Vec3> {
    closed([lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)].into_iter())
}

#[cfg(test)]
mod tests {
    use super::{super::grid::Grid, *};
    fn all() -> Vec<Field> {
        let f = |kind, x, y, side| {
            let net = Net { kind, cell: Vec2::new(x, y), side, second: true };
            Field { net, base: Vec2::new(3.0, -2.0), size: [3, 3] }
        };
        vec![
            f(GridKind::Square, 1.0, 0.5, 0.0),
            f(GridKind::Iso, 2.0, 1.0, 0.0),
            f(GridKind::Stagger, 2.0, 1.0, 0.0),
            f(GridKind::Hex, 1.0, 1.2, 0.6),
            f(GridKind::HexFlat, 1.2, 1.0, 0.6),
        ]
    }
    #[test]
    fn what_is_there_stays_where_it_is_when_a_map_grows() {
        for f in all() {
            for at in [(-1, 0), (0, -1), (3, 1), (1, 3), (-3, 5), (4, -2)] {
                let mut g = Grid::read("###\n###\n###");
                let by = g.put_on(f.net.kind, at.0, at.1, 'o');
                let new = Field { base: f.corner(by, g.size()), size: g.size(), ..f };
                assert_eq!(g.at(at.0 + by.0, at.1 + by.1), 'o');
                for c in [(0, 0), (1, 2), at] {
                    let far = f.middle(c).distance(new.middle((c.0 + by.0, c.1 + by.1)));
                    assert!(far < 1e-3, "{:?} {at:?} {c:?}: {far}", f.net.kind);
                }
            }
        }
    }
    #[test]
    fn a_way_goes_from_neighbour_to_neighbour() {
        for f in all() {
            let w = f.way((0, 0), (7, 4));
            assert_eq!((w[0], w[w.len() - 1]), ((0, 0), (7, 4)), "{:?}", f.net.kind);
            for p in w.windows(2) {
                let (n, count) = f.net.around(p[0].0, p[0].1, f.size[1]);
                assert!(n[..count].contains(&p[1]), "{:?} {p:?}", f.net.kind);
            }
        }
    }
    #[test]
    fn a_brush_has_the_mouse_in_its_middle() {
        for f in all() {
            let n = |wide: i32| f.trail((5, 5), (5, 5), Tip { size: [wide; 2], piece: false }).len();
            let two = match f.net.kind {
                GridKind::Square | GridKind::Iso => 4,
                GridKind::Stagger => 5,
                GridKind::Hex | GridKind::HexFlat => 7,
            };
            assert_eq!((n(1), n(2)), (1, two), "{:?}", f.net.kind);
            let piece = Tip { size: [3, 2], piece: true };
            assert_eq!(f.trail((5, 5), (5, 5), piece).len(), 6);
        }
    }
    #[test]
    fn the_rim_holds_every_cell() {
        for f in all() {
            let (lo, hi) = (f.base - 1e-3, f.base + f.extent() + 1e-3);
            assert!(f.rim().iter().all(|p| p.truncate().cmpge(lo).all() && p.truncate().cmple(hi).all()));
            assert_eq!(f.seen(f.base, f.base + f.extent()), [0, 0, 3, 3], "{:?}", f.net.kind);
        }
    }
}
