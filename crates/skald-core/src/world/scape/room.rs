//! Häuser und andere große Dinge der Szene: Wo sie stehen, wächst nichts durch Wände und Dach.
use super::Scape;
use crate::world::World;
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::{collections::HashSet, sync::Arc};

/// Was eine kleinere halbe Kante hat, steht zwischen den Pflanzen, statt sie zu verdrängen
const LEAST: f32 = 0.7;
/// Größeres ist kein Haus, sondern Gelände
const MOST: f32 = 40.0;

/// Grundfläche eines Dings
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct House {
    mid: Vec2,
    right: Vec2,
    half: Vec2,
}
impl House {
    /// Abstand zu seiner Wand, innen 0
    fn away(&self, p: Vec2) -> f32 {
        let d = p - self.mid;
        let own = Vec2::new(d.dot(self.right), d.dot(self.right.perp()));
        (own.abs() - self.half).max(Vec2::ZERO).length()
    }
    /// Halbe Kanten des Rechtecks darum, das nach Norden zeigt
    fn reach(&self) -> Vec2 {
        self.right.abs() * self.half.x + self.right.perp().abs() * self.half.y
    }
}
impl Scape {
    /// Was nicht mehr da ist: gefällt, oder ein Haus steht an seiner Stelle
    pub(super) fn count_gone(&mut self) {
        self.gone = if self.built.is_empty() {
            self.felled.clone()
        } else {
            Arc::new(self.felled.union(&self.built).copied().collect())
        };
    }
}
impl World {
    fn houses(&self) -> Vec<House> {
        let one = |e: &crate::world::Entity| {
            let fixed = e.visible && e.char.is_none() && e.held.is_none() && e.attach.is_none();
            let firm = e.body.as_ref().is_some_and(|b| b.on && b.mass <= 0.0);
            // Straßen, Mauern und Zäune des Landes räumen selbst
            if !fixed || !firm || e.tags.iter().any(|t| t == "land") {
                return None;
            }
            let m = self.models.get(&e.model).filter(|m| !m.ground)?;
            let half = (m.max - m.min) * 0.5 * e.scale.abs();
            let mid = e.pos + e.rot * ((m.max + m.min) * 0.5 * e.scale);
            if half.x.min(half.y).min(half.z) < LEAST || half.x.max(half.z) > MOST {
                return None;
            }
            // Nur was auf dem Boden steht oder in ihm steckt
            let y = self.ground(mid.x, mid.z);
            let stands = mid.y - half.y < y + 1.5 && mid.y + half.y > y + 0.5;
            let right = (e.rot * Vec3::X).xz().normalize_or(Vec2::X);
            stands.then_some(House { mid: mid.xz(), right, half: half.xz() })
        };
        self.entities.iter().filter_map(one).collect()
    }
    /// Platz machen für alles Große, was in der Szene steht. Ändert sich nichts daran, geschieht nichts
    pub(crate) fn make_room(&mut self) {
        if self.scape.as_ref().is_none_or(|s| s.country.flora.kinds.is_empty()) {
            return;
        }
        let houses = self.houses();
        let Some(s) = self.scape.as_mut().filter(|s| s.houses != houses) else { return };
        let c = s.country.clone();
        let mut built = HashSet::new();
        for h in &houses {
            for (k, kind) in c.flora.kinds.iter().enumerate() {
                let r = h.reach() + c.flora.widest(k);
                let own = |o: &skald_land::flora::Kind| std::ptr::eq(o, kind);
                let near = c.flora.some(&c.land, h.mid - r, h.mid + r, &own, &HashSet::new());
                built.extend(near.iter().filter(|p| h.away(p.pos.xz()) < c.flora.crown(p)).map(|p| p.id));
            }
        }
        let same = s.built.is_empty() && built.is_empty();
        s.houses = houses;
        if same {
            return;
        }
        s.built = Arc::new(built);
        s.count_gone();
        // Stämme, die schon standen, entstehen neu, soweit sie noch dürfen
        let old: Vec<u32> = std::mem::take(&mut s.trunks).values().flat_map(|t| t.bodies()).collect();
        old.into_iter().for_each(|t| self.phys.remove(t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_house_knows_its_walls() {
        // Um 90 Grad gedreht: lang von Nord nach Süd
        let h = House { mid: Vec2::new(10.0, 0.0), right: Vec2::Y, half: Vec2::new(5.0, 2.0) };
        assert_eq!(h.away(Vec2::new(11.0, 4.0)), 0.0);
        assert!((h.away(Vec2::new(10.0, 8.0)) - 3.0).abs() < 1e-5 && (h.away(Vec2::new(14.0, 0.0)) - 2.0).abs() < 1e-5);
        assert_eq!(h.reach(), Vec2::new(2.0, 5.0));
    }
}
