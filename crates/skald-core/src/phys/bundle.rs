//! Viele Sehstrahlen auf einmal, auf mehreren Kernen: Fühler eines Schwarms, Deckung hinter hundert Punkten, ein Radar.
use super::{Hit, Phys, Sight, cast::hit_ground};
use crate::{assets::Height, scene::ColliderDesc};
use glam::{Quat, Vec3};
use rayon::prelude::*;

/// Ein Kern nimmt mindestens so viele, darunter lohnt sich das Verteilen nicht
const LEAST: usize = 24;

/// Ein Strahl: woher, wohin (Länge 1), wie weit
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec3,
    pub dir: Vec3,
    pub max: f32,
}
impl Phys {
    /// Erstes Hindernis jedes Strahls, in ihrer Reihenfolge. Mit `radius` sind es Kugeln, den Boden spürt ihre Mitte
    pub fn looks(&self, all: &[Beam], radius: f32, h: Option<&Height>, s: &Sight) -> Vec<Option<Hit>> {
        let ball = ColliderDesc { shape: "sphere".into(), size: vec![radius], ..Default::default() };
        let one = |b: &Beam| {
            if radius <= 0.0 || b.dir == Vec3::ZERO || !b.from.is_finite() {
                return self.look(b.from, b.dir, b.max, h, s);
            }
            // Eine Kugel hat immer eine Form, das geht nie schief
            let solid = self.cast(&ball, b.from, Quat::IDENTITY, b.dir, b.max, s).ok().flatten();
            let limit = solid.as_ref().map_or(b.max, |h| h.dist);
            h.and_then(|h| hit_ground(b.from, b.dir, limit, h)).or(solid)
        };
        if all.len() < 2 * LEAST {
            return all.iter().map(one).collect();
        }
        all.par_iter().with_min_len(LEAST).map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn many_rays_find_what_one_ray_finds() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.5], ..Default::default() };
        for k in 0..20u32 {
            let at = Quat::from_rotation_y(k as f32 * 0.31) * (Vec3::Z * (4.0 + k as f32));
            p.fixed(k + 1, &d, "", at, Quat::IDENTITY, Vec3::ONE).unwrap();
        }
        p.step(1.0 / 60.0, |_, _, _| {});
        let all: Vec<Beam> = (0..500)
            .map(|k| Beam { from: Vec3::ZERO, dir: Quat::from_rotation_y(k as f32 * 0.0125) * Vec3::Z, max: 30.0 })
            .collect();
        let flat = Height::flat();
        let many = p.looks(&all, 0.0, Some(flat), &Sight::default());
        for (b, h) in all.iter().zip(&many) {
            let one = p.look(b.from, b.dir, b.max, Some(flat), &Sight::default());
            assert_eq!(h.as_ref().map(|h| (h.entity, h.dist)), one.map(|h| (h.entity, h.dist)));
        }
        let hits = |v: &[Option<Hit>]| v.iter().flatten().count();
        // Dicke Strahlen bleiben früher und öfter hängen
        let thick = p.looks(&all, 0.3, None, &Sight::default());
        assert!(hits(&many) > 100 && hits(&thick) > hits(&many));
    }
}
