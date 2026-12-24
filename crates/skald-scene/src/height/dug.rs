//! Boden, den das Spiel ändert: Über dem Land liegt, was gegraben und aufgeschüttet wurde. Karten von Zonen ändern sich
//! nicht, dort gilt die Karte.
use super::{Height, Source};
use glam::{Vec2, Vec3};
use skald_land::{
    Dig, Dug,
    dig::{Area, Rooms, STEP},
};
use std::sync::Arc;

/// Der Boden nach dem Graben
pub struct Changed {
    pub height: Height,
    /// Darin ist er anders, in Weltkoordinaten
    pub area: Area,
    /// Kubikmeter, die fehlen. Negativ: die dazukamen
    pub volume: f32,
}
impl Height {
    /// Was gegraben wurde, gezählt ab der Mitte des Landes
    pub fn dug(&self) -> Option<&Arc<Dug>> {
        self.dug.as_ref()
    }
    /// Derselbe Boden mit anderem Gegrabenem
    pub fn with_dug(&self, dug: Option<Arc<Dug>>) -> Self {
        Self { dug: dug.filter(|d| self.is_land() && !d.is_empty()), ..self.clone() }
    }
    /// `rooms`: was das Land dazu sagt. `None`: Hier liegt kein Land, oder es gibt nichts zu ändern
    pub fn dig(&self, d: Dig, rooms: impl FnOnce(&Dig) -> Rooms) -> Option<Changed> {
        let Source::Land(c, o) = self.source(d.at.x, d.at.y) else { return None };
        let by = Vec2::new(o.x, o.z);
        let own = Dig { at: d.at - by, level: d.level.map(|y| y - o.y), ..d };
        let old = self.dug.clone().unwrap_or_default();
        let done = old.dig(&own, &rooms(&own), &|p| c.at(p))?;
        let height = Self { dug: Some(Arc::new(done.dug)), ..self.clone() };
        Some(Changed { height, area: (done.area.0 + by, done.area.1 + by), volume: done.volume })
    }
    /// So viel höher als das Land liegt der Boden an einer Stelle, die ab dessen Mitte zählt
    #[inline]
    pub(super) fn up(&self, p: Vec2) -> f32 {
        self.dug.as_ref().map_or(0.0, |d| d.at(p))
    }
    /// `n`: Normale des Landes dort
    pub(super) fn tilt(&self, p: Vec2, n: Vec3) -> Vec3 {
        let Some(d) = &self.dug else { return n };
        let g = |e: Vec2| (d.at(p + e) - d.at(p - e)) / (2.0 * STEP);
        let g = Vec2::new(g(Vec2::X * STEP), g(Vec2::Y * STEP));
        if g == Vec2::ZERO {
            return n;
        }
        // Gefälle zählen sich zusammen, Normalen nicht
        let y = n.y.max(1e-3);
        Vec3::new(n.x / y - g.x, 1.0, n.z / y - g.y).normalize()
    }
    /// Rechtecke, in denen anders gegraben ist
    pub(super) fn redug(&self, other: &Self) -> Vec<Area> {
        let all = match (&self.dug, &other.dug) {
            (None, None) => return vec![],
            (Some(a), Some(b)) if Arc::ptr_eq(a, b) => return vec![],
            (Some(a), Some(b)) => a.changes(b),
            (Some(a), None) | (None, Some(a)) => a.areas(),
        };
        let by = self.land.as_ref().map_or(Vec2::ZERO, |l| Vec2::new(l.1.x, l.1.z));
        all.into_iter().map(|(lo, hi)| (lo + by, hi + by)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::height::Soil;
    /// Ein Hang, der nach +x ansteigt
    struct Slope;
    impl Soil for Slope {
        fn at(&self, p: Vec2) -> f32 {
            p.x * 0.5
        }
        fn normal(&self, _: Vec2) -> Vec3 {
            Vec3::new(-0.5, 1.0, 0.0).normalize()
        }
        fn wide(&self, p: Vec2) -> f32 {
            self.at(p)
        }
        fn gap(&self, _: Vec3) -> bool {
            false
        }
        fn open(&self, _: Vec2) -> bool {
            false
        }
        fn size(&self) -> (f32, usize) {
            (100.0, 101)
        }
    }
    #[test]
    fn a_hole_moves_with_its_land() {
        let h = Height::of_land(Arc::new(Slope)).moved(Vec3::new(10.0, 2.0, 0.0));
        let d = Dig { flat: 0.5, ..Dig::new(Vec2::new(14.0, 0.0), 2.0, 1.0) };
        let c = h.dig(d, Rooms::free).unwrap();
        assert!((h.at(14.0, 0.0) - 4.0).abs() < 1e-4 && (c.height.at(14.0, 0.0) - 3.0).abs() < 0.01);
        assert_eq!(c.height.wide(14.0, 0.0), c.height.at(14.0, 0.0));
        assert!(c.area.0.x > 11.0 && c.area.1.x < 17.0 && c.volume > 0.0);
        // In der Mitte ist der Grund so geneigt wie der Hang, an der Wand steiler
        assert!(c.height.normal(14.0, 0.0).distance(h.normal(14.0, 0.0)) < 0.02);
        assert!(c.height.normal(15.5, 0.0).y < h.normal(15.5, 0.0).y - 0.05);
        let all = h.changes(&c.height).unwrap();
        assert!(!all.is_empty() && all.iter().all(|a| a.0.x <= 17.0 && a.1.x >= 11.0));
        assert_eq!(c.height.changes(&c.height.clone()), Some(vec![]));
        assert_eq!(c.height.with_dug(None).at(14.0, 0.0), h.at(14.0, 0.0));
    }
    #[test]
    fn a_map_over_the_land_stays_as_it_is() {
        let h = Height::of_land(Arc::new(Slope)).with(&Height::new(3, -4.0, 4.0, vec![1.0; 9]));
        assert!(h.dig(Dig::new(Vec2::ZERO, 2.0, 1.0), Rooms::free).is_none());
        assert!(Height::flat().dig(Dig::new(Vec2::ZERO, 2.0, 1.0), Rooms::free).is_none());
    }
}
