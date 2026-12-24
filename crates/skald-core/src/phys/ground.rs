//! Boden unter Figuren: das Gelände oder die Oberseite eines festen Körpers, was höher liegt.
use super::{Phys, g, layer::*, v};
use crate::assets::Height;
use glam::Vec3;
use rapier3d::{
    parry::{bounding_volume::Aabb, query::Ray},
    prelude::*,
};

/// Stelle, auf der etwas stehen kann
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub y: f32,
    pub normal: Vec3,
    /// Ding, dem die Fläche gehört, 0 = Gelände
    pub entity: u32,
    /// Bis zu diesem Anteil ist der Weg vom Leib zu dieser Stelle frei, 1 = keine Wand dazwischen. Nur bei Tieren geprüft
    pub free: f32,
}
/// Der Boden, wie ihn eine Figur sieht: ohne ihren eigenen Körper
#[derive(Clone, Copy)]
pub struct Footing<'a> {
    phys: &'a Phys,
    height: Option<&'a Height>,
    own: Option<ColliderHandle>,
    /// Feste Körper in Reichweite. Ohne sie zählt nur das Gelände, das kostet fast nichts.
    pub near: bool,
}

/// So tief wird unter dem Eingang einer Höhle nach Boden gesucht
const DEEP: f32 = 80.0;

impl Phys {
    pub fn footing<'a>(&'a self, height: Option<&'a Height>, id: u32) -> Footing<'a> {
        Footing { phys: self, height, own: self.fixed.get(&id).copied(), near: true }
    }
    /// Was Figuren aufhält und trägt: feste und schwere lose Körper, nicht der eigene
    pub(super) fn solid(own: Option<ColliderHandle>) -> QueryFilter<'static> {
        let mut f = QueryFilter::default().groups(group(FEEL, FIXED | FIRM));
        f.exclude_collider = own;
        f
    }
}
impl Footing<'_> {
    /// Nachsehen, ob zwischen diesen Ecken überhaupt ein fester Körper liegt.
    pub fn within(mut self, lo: Vec3, hi: Vec3) -> Self {
        let q = self.phys.w.query_pipeline_with_filter(Phys::solid(self.own));
        self.near = q.intersect_aabb_conservative(Aabb::new(v(lo), v(hi))).next().is_some();
        self
    }
    /// Boden für Figuren, die durch Körper hindurchgehen: das Gelände. In einer Welt ohne Gelände tragen Körper auch sie,
    /// sonst fielen Tote und Unsichtbare für immer
    pub fn passing(self) -> Self {
        if self.void() { self } else { self.terrain_only() }
    }
    /// Gibt es gar kein Gelände? `height = "none"`
    pub fn void(&self) -> bool {
        self.height.is_some_and(|h| h.is_none())
    }
    /// Nur das Gelände
    pub fn terrain_only(mut self) -> Self {
        self.near = false;
        self
    }
    pub fn terrain(&self, x: f32, z: f32) -> Ground {
        let (y, normal) = self.height.map_or((0.0, Vec3::Y), |h| (h.at(x, z), h.normal(x, z)));
        Ground { y, normal, entity: 0, free: 1.0 }
    }
    /// Oberste Fläche zwischen `from` und `down` Metern darunter. Das Gelände trägt immer, auch weiter unten oder oben.
    pub fn top(&self, x: f32, z: f32, from: f32, down: f32) -> Ground {
        let soil = self.terrain(x, z);
        if self.hollow(Vec3::new(x, from, z), soil.y) {
            let deep = down.max(DEEP);
            return self.solid(x, z, from, deep).unwrap_or(Ground { y: from - deep, ..soil });
        }
        self.solid(x, z, from, down).filter(|s| s.y > soil.y).unwrap_or(soil)
    }
    /// Trägt der Boden hier nicht, weil `from` in einer Höhle liegt oder über ihrem Eingang?
    fn hollow(&self, from: Vec3, soil: f32) -> bool {
        self.height.is_some_and(|h| {
            h.is_land() && if from.y < soil - 0.3 { self.inside(from) } else { h.open(from.x, from.z) }
        })
    }
    /// Ist über dieser Stelle die Luft einer Höhle?
    pub fn inside(&self, p: Vec3) -> bool {
        self.height.is_some_and(|h| [0.1, 0.6, 1.2].iter().any(|y| h.gap(p + Vec3::Y * *y)))
    }
    /// Wie `top`, aber ohne Gelände. Ein Körper, in dem der Strahl beginnt, zählt nicht.
    pub fn solid(&self, x: f32, z: f32, from: f32, down: f32) -> Option<Ground> {
        if !self.near {
            return None;
        }
        let ray = Ray::new(v(Vec3::new(x, from, z)), v(Vec3::NEG_Y));
        let q = self.phys.w.query_pipeline_with_filter(Phys::solid(self.own));
        let mut best: Option<Ground> = None;
        for (_, c, hit) in q.intersect_ray(ray, down, true) {
            let y = from - hit.time_of_impact;
            if hit.time_of_impact < 1e-4 || best.is_some_and(|b| b.y >= y) {
                continue;
            }
            let n = g(hit.normal);
            let normal = if n.y < 0.0 { -n } else { n };
            best = Some(Ground { y, normal, entity: c.user_data as u32, free: 1.0 });
        }
        best
    }
    /// Anteil der Strecke, der frei von festen Körpern ist
    pub fn clear(&self, from: Vec3, to: Vec3) -> f32 {
        let way = to - from;
        if !self.near || way.length_squared() < 1e-6 {
            return 1.0;
        }
        let q = self.phys.w.query_pipeline_with_filter(Phys::solid(self.own));
        q.cast_ray(&Ray::new(v(from), v(way)), 1.0, true).map_or(1.0, |(_, t)| t)
    }
    /// Neigung im Großen: Normale aus vier Proben im Abstand `r`. Einzelne Zacken und Kanten fallen heraus.
    pub fn wide(&self, at: Vec3, r: f32) -> Vec3 {
        let [l, r_, b, f] = self.around(at, r, r * 2.0).map(|g| g.y);
        Vec3::new(l - r_, 2.0 * r, b - f).normalize()
    }
    /// Boden links, rechts, hinten (−z) und vorne (+z) im Abstand `r`, gesucht ab `up` über `at`
    pub fn around(&self, at: Vec3, r: f32, up: f32) -> [Ground; 4] {
        [(-r, 0.0), (r, 0.0), (0.0, -r), (0.0, r)].map(|(x, z)| self.top(at.x + x, at.z + z, at.y + up, up * 2.0 + 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phys::tests::boxed;
    #[test]
    fn highest_surface_below_the_start_counts() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(0.0, 3.0, 0.0), Vec3::new(2.0, 0.1, 2.0));
        boxed(&mut p, 2, Vec3::new(0.0, 0.2, 0.0), Vec3::new(1.0, 0.2, 1.0));
        p.step(0.016, |_, _, _| {});
        let f = p.footing(None, 0);
        let at = |from| (f.top(0.5, 0.5, from, 9.0).y, f.top(0.5, 0.5, from, 9.0).entity);
        assert!((at(5.0).0 - 3.1).abs() < 1e-4 && at(5.0).1 == 1);
        assert!((at(2.0).0 - 0.4).abs() < 1e-4 && at(2.0).1 == 2);
        // Im Körper begonnen: er zählt nicht
        assert_eq!(at(0.3), (0.0, 0));
        // Eigener Körper und zu weit weg
        assert_eq!(p.footing(None, 2).top(0.5, 0.5, 2.0, 9.0).entity, 0);
        assert_eq!(f.top(0.5, 0.5, 5.0, 1.0).entity, 0);
        assert!(!f.within(Vec3::splat(20.0), Vec3::splat(21.0)).near && f.within(Vec3::ZERO, Vec3::ONE).near);
    }
}
