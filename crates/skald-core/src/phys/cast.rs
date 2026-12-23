//! Durch die Welt tasten: Sehstrahlen.
use super::{Phys, g, group, v};
use crate::assets::Height;
use glam::Vec3;
use rapier3d::{parry::query::Ray, prelude::*};

pub struct Hit {
    pub entity: u32,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
}

impl Phys {
    /// Erstes Hindernis in dieser Richtung, höchstens `max` Meter weit. Mit `h` zählt auch der Boden.
    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32, h: Option<&Height>) -> Option<Hit> {
        self.ray_past(from, dir, max, h, 0)
    }
    /// Wie `ray`, geht aber durch das Ding `past` hindurch. 0: durch keines
    pub fn ray_past(&self, from: Vec3, dir: Vec3, max: f32, h: Option<&Height>, past: u32) -> Option<Hit> {
        let d = dir.normalize_or_zero();
        let other = |_: ColliderHandle, c: &Collider| c.user_data as u32 != past;
        let f = QueryFilter::default().groups(group(Group::GROUP_4, Group::GROUP_1 | Group::GROUP_3));
        let f = if past == 0 { f } else { f.predicate(&other) };
        let solid =
            self.w.query_pipeline_with_filter(f).cast_ray_and_get_normal(&Ray::new(v(from), v(d)), max, true).map(
                |(c, i)| Hit {
                    entity: self.w.colliders[c].user_data as u32,
                    pos: from + d * i.time_of_impact,
                    normal: g(i.normal),
                    dist: i.time_of_impact,
                },
            );
        let limit = solid.as_ref().map_or(max, |b| b.dist);
        h.and_then(|h| hit_ground(from, d, limit, h)).or(solid)
    }
}
/// Boden: in Schritten entlanggehen, dann verfeinern
fn hit_ground(from: Vec3, d: Vec3, limit: f32, h: &Height) -> Option<Hit> {
    let below = |t: f32| {
        let p = from + d * t;
        p.y < h.at(p.x, p.z)
    };
    let (mut a, mut t) = (0.0, 0.0f32);
    while t < limit {
        t = (t + 0.1 + (from + d * t).distance(from) * 0.02).min(limit);
        if below(t) {
            let mut b = t;
            for _ in 0..12 {
                let m = (a + b) * 0.5;
                if below(m) { b = m } else { a = m }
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
    fn mesh_collider_stops_rays_from_both_sides() {
        let mut p = Phys::default();
        p.add_mesh("wand", &[[Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 2.0, 0.0)]]).unwrap();
        let d = ColliderDesc { shape: "mesh".into(), size: vec![], offset: Vec3::ZERO };
        p.fixed(7, &d, "wand", Vec3::new(3.0, 0.0, 0.0), Quat::IDENTITY, Vec3::splat(2.0)).unwrap();
        p.step(0.016, |_, _, _| {});
        // Mit Größe 2 reicht die Wand bis 4 m Höhe
        assert!((p.ray(Vec3::new(0.0, 3.0, 0.0), Vec3::X, 9.0, None).unwrap().dist - 3.0).abs() < 1e-3);
        assert!((p.ray(Vec3::new(5.0, 1.0, 0.0), -Vec3::X, 9.0, None).unwrap().dist - 2.0).abs() < 1e-3);
        assert!(p.fixed(8, &d, "fehlt", Vec3::ZERO, Quat::IDENTITY, Vec3::ONE).is_err());
    }
}
