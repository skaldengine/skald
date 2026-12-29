use super::{Shell, Volume, room::Room};
use crate::{
    land::{Land, Use},
    noise::{fbm, smooth},
    tile::{Corner, pack},
};
use glam::{Vec2, Vec3Swizzles};
use rayon::prelude::*;

impl Land {
    pub fn skin(&self, v: &Volume, s: &Shell) -> Vec<Corner> {
        let room = Room::new(&self.volumes, v);
        let grounds: Vec<Option<usize>> =
            room.0.iter().map(|v| self.desc.ground_or_none(&v.desc.ground).ok().flatten()).collect();
        let sides = self.desc.ground.iter().position(|g| g.sides);
        let set = self.setting();
        s.points
            .par_iter()
            .zip(&s.normals)
            .map(|(p, n)| {
                let own = grounds[room.nearest(*p).0];
                let rock = own.or(sides).unwrap_or(0);
                let h = self.height(p.xz(), 1.0, Use::Walk);
                let g = -Vec2::new(n.x, n.z) / n.y.max(0.02);
                let facts = set.facts_on(p.xz(), p.y, g);
                let mut w = self.paint(p.xz(), &facts, 0.5);
                let off = (p.y - h).abs();
                let deep = if own.is_some() { smooth(0.1, 0.8, off) } else { smooth(0.2, 1.6, off) };
                let deep = deep.max(1.0 - smooth(-0.1, 0.35, n.y)) * smooth(0.02, 0.3, off);
                let away = room.away(p.xz());
                let far = room.0.iter().map(|v| v.away(p.xz()) / v.points[0][3].max(1.0)).fold(f32::MAX, f32::min);
                let blown =
                    smooth(0.7, 0.92, n.y) * (1.0 - smooth(1.0, 11.0, away + fbm(p.xz() / 3.5, 63, 3, 0.6, 0.0) * 9.0));
                let deep = if v.hollow() { deep * (1.0 - 0.9 * blown) } else { deep };
                w.iter_mut().for_each(|w| *w *= 1.0 - deep);
                w[rock] += deep;
                let under = (h - p.y).max(0.0);
                let light = facts.light * if v.hollow() { day(under, far) } else { 1.0 };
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
