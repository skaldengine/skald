//! Körperteile: wo ein Treffer sitzt und wo es weh tut.
use super::super::{Animator, Rig};
use glam::Vec3;

/// Teil eines Menschen. 0 = links, 1 = rechts
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Head,
    Chest,
    Belly,
    Arm(usize),
    Leg(usize),
}
impl Area {
    pub const ALL: [Area; 7] =
        [Area::Head, Area::Chest, Area::Belly, Area::Arm(0), Area::Arm(1), Area::Leg(0), Area::Leg(1)];
    pub fn index(self) -> usize {
        match self {
            Area::Head => 0,
            Area::Chest => 1,
            Area::Belly => 2,
            Area::Arm(k) => 3 + k.min(1),
            Area::Leg(k) => 5 + k.min(1),
        }
    }
    pub fn name(self) -> &'static str {
        ["head", "chest", "belly", "arm_l", "arm_r", "leg_l", "leg_r"][self.index()]
    }
    /// So heißt die Animation, mit der sie auf dieses Knie geht
    pub fn knee(self) -> &'static str {
        if self == Area::Leg(0) { "knee_l" } else { "knee_r" }
    }
}
impl Rig {
    /// Zu welchem Teil ein Knochen gehört, auch ein Finger oder ein Wirbel. `None`: kein Mensch
    pub fn area(&self, bone: usize) -> Option<Area> {
        if !self.human() {
            return None;
        }
        let [hips, spine, chest, neck, head] = self.spine;
        let mut at = Some(bone);
        while let Some(b) = at {
            for k in 0..2 {
                if b == self.arm[k].a || b == self.clav[k] {
                    return Some(Area::Arm(k));
                }
                if b == self.leg[k].a {
                    return Some(Area::Leg(k));
                }
            }
            match b {
                _ if b == neck || b == head => return Some(Area::Head),
                _ if b == chest => return Some(Area::Chest),
                _ if b == spine || b == hips => return Some(Area::Belly),
                _ => at = usize::try_from(self.parent[b]).ok(),
            }
        }
        Some(Area::Belly)
    }
}
/// Abstand eines Punkts von einer Strecke
fn off(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-8)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}
impl Animator {
    /// Welcher Teil einer Stelle der Welt am nächsten ist
    pub fn struck(&self, at: Vec3) -> Area {
        let (g, rig) = (|b: usize| self.global[b].1, &self.rig);
        let [hips, _, chest, neck, head] = rig.spine;
        // Größe aus den Knochen selbst: Rumpf von der Hüfte bis zum Hals, bei 1,80 m 54 cm
        let u = (g(hips).distance(g(neck)) / 0.54).max(1e-3);
        let top = g(head) + self.global[head].0 * Vec3::Y * (0.12 * u);
        let mut all = vec![
            (Area::Head, off(at, g(head), top) - 0.10 * u),
            (Area::Chest, off(at, g(chest), g(neck)) - 0.17 * u),
            (Area::Belly, off(at, g(hips), g(chest)) - 0.15 * u),
        ];
        for k in 0..2 {
            for (l, r, area) in [(&rig.arm[k], 0.05, Area::Arm(k)), (&rig.leg[k], 0.08, Area::Leg(k))] {
                all.push((area, off(at, g(l.a), g(l.b)).min(off(at, g(l.b), g(l.c))) - r * u));
            }
        }
        all.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(Area::Chest, |a| a.0)
    }
}
