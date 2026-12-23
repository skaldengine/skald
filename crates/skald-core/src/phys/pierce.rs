//! Schüsse: durch feste Dinge hindurch, mit Ein- und Austritt.
use super::{Phys, g, group, v};
use glam::Vec3;
use rapier3d::{parry::query::Ray, prelude::*};

/// Wo ein Strahl in ein festes Ding eintritt und wo er es verlässt
#[derive(Clone, Copy, Debug)]
pub struct Bore {
    pub entity: u32,
    pub normal: Vec3,
    pub dist: f32,
    /// Hinter dieser Strecke ist es zu Ende
    pub end: f32,
}
/// Eine einzelne Fläche ohne Rückseite gilt als so dickes Blech
const SHEET: f32 = 0.02;

impl Phys {
    /// Nächstes festes Ding ab `start` Metern. `dir` hat die Länge 1. Dinge in `skip` lässt er aus.
    pub fn bore(&self, from: Vec3, dir: Vec3, start: f32, max: f32, skip: &[u32]) -> Option<Bore> {
        let free = |_: ColliderHandle, c: &Collider| !skip.contains(&(c.user_data as u32));
        let f = QueryFilter::default().groups(group(Group::GROUP_4, Group::GROUP_1 | Group::GROUP_3)).predicate(&free);
        let ray = Ray::new(v(from + dir * start), v(dir));
        let (h, i) = self.w.query_pipeline_with_filter(f).cast_ray_and_get_normal(&ray, max - start, true)?;
        let c = &self.w.colliders[h];
        let dist = start + i.time_of_impact;
        // Von knapp dahinter bis zur nächsten Fläche desselben Dings
        let inside = dist + 1e-3;
        let ray = Ray::new(v(from + dir * inside), v(dir));
        let thick = c.shape().cast_ray(c.position(), &ray, 1e3, false).map_or(SHEET, |t| t + 1e-3);
        Some(Bore { entity: c.user_data as u32, normal: g(i.normal), dist, end: dist + thick.max(1e-3) })
    }
}

/// Eintritt eines Strahls in eine Kapsel, `None` daneben. Wer schon drin ist, trifft bei 0.
pub fn ray_capsule(from: Vec3, dir: Vec3, (a, b): (Vec3, Vec3), r: f32) -> Option<f32> {
    let ball = |c: Vec3| {
        let m = from - c;
        let (b, q) = (m.dot(dir), m.length_squared() - r * r);
        let d = b * b - q;
        (d >= 0.0).then(|| if q <= 0.0 { 0.0 } else { -b - d.sqrt() }).filter(|t| *t >= 0.0)
    };
    let (ab, m) = (b - a, from - a);
    let l = ab.length_squared();
    if l < 1e-8 {
        return ball(a);
    }
    // Mantel: alles senkrecht zur Achse betrachtet
    let (d, n) = (dir - ab * (dir.dot(ab) / l), m - ab * (m.dot(ab) / l));
    let (qa, qb, qc) = (d.length_squared(), d.dot(n), n.length_squared() - r * r);
    let mut first = None;
    let on = |t: f32| (0.0..=1.0).contains(&((m + dir * t).dot(ab) / l));
    if qc <= 0.0 && on(0.0) {
        return Some(0.0);
    }
    let disc = qb * qb - qa * qc;
    if qa > 1e-8 && disc >= 0.0 {
        first = Some((-qb - disc.sqrt()) / qa).filter(|t| *t >= 0.0 && on(*t));
    }
    [first, ball(a), ball(b)].into_iter().flatten().min_by(f32::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    use glam::Quat;
    #[test]
    fn capsules() {
        let c = (Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 1.0, -5.0));
        let hit = |y: f32| ray_capsule(Vec3::new(0.0, y, 0.0), Vec3::NEG_Z, c, 0.2);
        assert!((hit(0.5).unwrap() - 4.8).abs() < 1e-4);
        assert!((hit(1.2 - 1e-4).unwrap() - 5.0).abs() < 1e-2);
        assert!(hit(1.3).is_none() && hit(-0.3).is_none());
        assert!(ray_capsule(Vec3::ZERO, Vec3::Z, c, 0.2).is_none(), "it is behind");
        assert_eq!(ray_capsule(c.0, Vec3::X, c, 0.2), Some(0.0));
        let up = ray_capsule(Vec3::new(0.0, -3.0, -5.0), Vec3::Y, c, 0.2).unwrap();
        assert!((up - 2.8).abs() < 1e-4);
    }
    #[test]
    fn goes_through_walls() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "box".into(), size: vec![0.1, 1.0, 1.0], offset: Vec3::ZERO };
        for (id, x) in [(5, 2.0), (6, 4.0)] {
            p.fixed(id, &d, "", Vec3::new(x, 0.0, 0.0), Quat::IDENTITY, Vec3::ONE).unwrap();
        }
        p.step(0.016, |_, _, _| {});
        let a = p.bore(Vec3::ZERO, Vec3::X, 0.0, 9.0, &[]).unwrap();
        assert!(a.entity == 5 && (a.dist - 1.9).abs() < 1e-3 && (a.end - 2.1).abs() < 3e-3, "{a:?}");
        let b = p.bore(Vec3::ZERO, Vec3::X, a.end + 1e-3, 9.0, &[]).unwrap();
        assert!(b.entity == 6 && (b.dist - 3.9).abs() < 1e-3);
        assert_eq!(p.bore(Vec3::ZERO, Vec3::X, 0.0, 9.0, &[5]).unwrap().entity, 6);
    }
}
