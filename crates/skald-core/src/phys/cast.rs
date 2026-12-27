use super::{Phys, Sight};
use crate::assets::Height;
use glam::Vec3;

pub struct Hit {
    pub entity: u32,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
}

impl Phys {
    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32, h: Option<&Height>) -> Option<Hit> {
        self.look(from, dir, max, h, &Sight::default())
    }
    pub fn look(&self, from: Vec3, dir: Vec3, max: f32, h: Option<&Height>, s: &Sight) -> Option<Hit> {
        if crate::FLAT {
            return None;
        }
        let d = dir.normalize_or_zero();
        if d == Vec3::ZERO || !from.is_finite() {
            return None;
        }
        let solid = self.see(from, d, max, s);
        let limit = solid.as_ref().map_or(max, |b| b.dist);
        h.and_then(|h| hit_ground(from, d, limit, h)).or(solid)
    }
}
const FAR: f32 = 24.0;
const STEEP: f32 = -0.7;
pub(super) const END: f32 = 1e5;

pub fn hit_ground(from: Vec3, d: Vec3, limit: f32, h: &Height) -> Option<Hit> {
    if d == Vec3::ZERO || !from.is_finite() || !d.is_finite() {
        return None;
    }
    let below = |t: f32| {
        let p = from + d * t;
        let y = if t > FAR { h.wide(p.x, p.z) } else { h.at(p.x, p.z) };
        (p.y < y && !h.gap(p), p.y - y)
    };
    let leap = if h.is_land() { 0.35 } else { 0.0 };
    let limit = limit.min(END);
    let mut over = 0.0;
    let (mut a, mut t) = (0.0, 0.0f32);
    while t < limit {
        t = (t + (0.1 + (from + d * t).distance(from) * 0.02).max(over * leap)).min(limit);
        let (hit, gap) = below(t);
        over = gap;
        if hit {
            let mut b = t;
            for _ in 0..12 {
                let m = (a + b) * 0.5;
                if below(m).0 { b = m } else { a = m }
            }
            if a > FAR && d.y < STEEP {
                let p = from + d * a;
                a += (p.y - h.at(p.x, p.z)) / -d.y;
                if a > limit {
                    return None;
                }
            }
            let p = from + d * a;
            return Some(Hit { entity: 0, pos: p, normal: h.normal(p.x, p.z), dist: a });
        }
        a = t;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    use glam::Quat;
    #[test]
    fn a_ray_without_a_direction_ends() {
        assert!(Phys::default().ray(Vec3::Y, Vec3::ZERO, f32::INFINITY, Some(Height::flat())).is_none());
        let down = Phys::default().ray(Vec3::Y, Vec3::NEG_Y, f32::INFINITY, Some(Height::flat())).unwrap();
        assert!((down.dist - 1.0).abs() < 1e-2);
    }
    #[test]
    fn mesh_collider_stops_rays_from_both_sides() {
        let mut p = Phys::default();
        p.add_mesh("wall", &[[Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 2.0, 0.0)]]).unwrap();
        let d = ColliderDesc { shape: "mesh".into(), size: vec![], ..Default::default() };
        p.fixed(7, &d, "wall", Vec3::new(3.0, 0.0, 0.0), Quat::IDENTITY, Vec3::splat(2.0)).unwrap();
        p.step(0.016, |_, _, _| {});
        assert!((p.ray(Vec3::new(0.0, 3.0, 0.0), Vec3::X, 9.0, None).unwrap().dist - 3.0).abs() < 1e-3);
        assert!((p.ray(Vec3::new(5.0, 1.0, 0.0), -Vec3::X, 9.0, None).unwrap().dist - 2.0).abs() < 1e-3);
        assert!(p.fixed(8, &d, "fehlt", Vec3::ZERO, Quat::IDENTITY, Vec3::ONE).is_err());
    }
}
