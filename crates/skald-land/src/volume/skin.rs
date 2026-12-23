//! Woraus die Wände einer Höhle bestehen: am Eingang aus dem, was dort auf dem Boden liegt, drinnen aus Fels. Was der
//! Hang verliert, rollt noch ein Stück hinein, und weiter reicht auch das Tageslicht nicht.
use super::{Shell, Volume};
use crate::{
    land::{Land, Use},
    noise::{fbm, smooth},
    tile::{Corner, pack},
};
use glam::{Vec2, Vec3Swizzles};
use rayon::prelude::*;

impl Land {
    /// Zu jedem Punkt des Netzes, was auch ein Punkt des Bodens weiß
    pub fn skin(&self, v: &Volume, s: &Shell) -> Vec<Corner> {
        let own = self.desc.ground_or_none(&v.desc.ground).ok().flatten();
        let rock = own.or_else(|| self.desc.ground.iter().position(|g| g.sides)).unwrap_or(0);
        let set = self.setting();
        let wide = v.points[0][3].max(1.0);
        s.points
            .par_iter()
            .zip(&s.normals)
            .map(|(p, n)| {
                let h = self.height(p.xz(), 1.0, Use::Walk);
                // Steiler als senkrecht gibt es für die Regeln des Bodens nicht
                let g = -Vec2::new(n.x, n.z) / n.y.max(0.02);
                let facts = set.facts_on(p.xz(), p.y, g);
                let mut w = self.paint(p.xz(), &facts, 0.5);
                let off = (p.y - h).abs();
                // Auf dem Boden gehört es zum Boden, sonst zum Fels
                let deep = if own.is_some() { smooth(0.1, 0.8, off) } else { smooth(0.2, 1.6, off) };
                let deep = deep.max(1.0 - smooth(-0.1, 0.35, n.y)) * smooth(0.02, 0.3, off);
                let away = v.away(p.xz());
                // Geröll und Erde von draußen, in Zungen immer dünner
                let blown =
                    smooth(0.7, 0.92, n.y) * (1.0 - smooth(1.0, 11.0, away + fbm(p.xz() / 3.5, 63, 3, 0.6, 0.0) * 9.0));
                let deep = if v.hollow() { deep * (1.0 - 0.9 * blown) } else { deep };
                w.iter_mut().for_each(|w| *w *= 1.0 - deep);
                w[rock] += deep;
                let under = (h - p.y).max(0.0);
                let light = facts.light * if v.hollow() { day(under, away / wide) } else { 1.0 };
                Corner {
                    y: p.y,
                    coarse: p.y,
                    normal: *n,
                    coarse_normal: *n,
                    ground: pack(&w),
                    light,
                    moist: facts.moist.max(if v.hollow() { 0.5 * smooth(1.0, 6.0, under) } else { 0.0 }),
                    canopy: 0.0,
                    water: 0.0,
                }
            })
            .collect()
    }
}
/// Tageslicht unter so viel Fels, so viele Halbmesser von der Öffnung entfernt: Sie wird mit dem Quadrat kleiner
fn day(under: f32, away: f32) -> f32 {
    let open = 1.0 / (1.0 + away * away * 1.4);
    1.0 + (open.max(0.1) - 1.0) * smooth(0.2, 2.8, under)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_gets_dark_inside() {
        assert_eq!((day(0.0, 0.0), day(9.0, 0.0), day(0.1, 5.0)), (1.0, 1.0, 1.0));
        assert!(day(9.0, 1.0) < 0.5 && day(9.0, 2.0) < day(9.0, 1.0));
        assert!((day(30.0, 1e30) - 0.1).abs() < 1e-6);
    }
}
