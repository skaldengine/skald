//! Durch die Welt tasten wie mit Händen: Strahlen, Kugeln und schräg liegende Körper gegen alles Feste und das Gelände.
//! Leichte lose Teile zählen nicht, an ihnen hält sich niemand fest. Schwere und Autos schon.
use super::{Hit, Phys, g, pose, v};
use crate::assets::Height;
use glam::{Quat, Vec3};
use rapier3d::{
    parry::{
        query::{Ray, ShapeCastOptions},
        shape::{Ball, Capsule},
    },
    prelude::*,
};

/// Ein Körper im Raum: Kapsel um `mid`, ihre halbe Länge zeigt entlang `half`
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    pub half: Vec3,
    pub radius: f32,
}
impl Blob {
    fn shape(&self, slim: f32) -> Capsule {
        Capsule::new_y(self.half.length().max(0.01), (self.radius - slim).max(0.01))
    }
    fn at(&self, mid: Vec3) -> Pose {
        pose(mid, Quat::from_rotation_arc(Vec3::Y, self.half.normalize_or(Vec3::Y)))
    }
}

/// Was eine Figur ertasten kann: alles Feste außer ihrem eigenen Körper
#[derive(Clone, Copy)]
pub struct Touch<'a> {
    pub phys: &'a Phys,
    pub height: Option<&'a Height>,
    pub own: u32,
}

impl Touch<'_> {
    fn filter(&self) -> QueryFilter<'static> {
        Phys::solid(self.phys.fixed.get(&self.own).copied())
    }
    /// Erste Fläche in Richtung `dir`. Ihre Normale zeigt immer dem Strahl entgegen.
    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Hit> {
        let d = dir.normalize_or_zero();
        if d == Vec3::ZERO || !from.is_finite() {
            return None;
        }
        let q = self.phys.w.query_pipeline_with_filter(self.filter());
        let solid = q.cast_ray_and_get_normal(&Ray::new(v(from), v(d)), max, true).map(|(c, i)| {
            let n = g(i.normal);
            Hit {
                entity: self.phys.w.colliders[c].user_data as u32,
                pos: from + d * i.time_of_impact,
                normal: if n.dot(d) > 0.0 { -n } else { n },
                dist: i.time_of_impact,
            }
        });
        let limit = solid.as_ref().map_or(max, |h| h.dist);
        self.soil(from, d, limit).or(solid)
    }
    /// Gelände in kurzen Stücken abgehen und verfeinern. Beginnt der Strahl darunter, zählt es nicht.
    fn soil(&self, from: Vec3, d: Vec3, limit: f32) -> Option<Hit> {
        let over = |t: f32| {
            let p = from + d * t;
            p.y - self.ground(p)
        };
        let limit = limit.min(super::cast::END);
        if over(0.0) < 0.0 {
            return None;
        }
        let (mut a, mut t) = (0.0, 0.0f32);
        while t < limit {
            t = (t + 0.12f32.max(t * 0.002)).min(limit);
            if over(t) < 0.0 {
                let mut b = t;
                for _ in 0..10 {
                    let m = (a + b) * 0.5;
                    if over(m) < 0.0 { b = m } else { a = m }
                }
                let p = from + d * a;
                return Some(Hit { entity: 0, pos: p, normal: self.slope(p), dist: a });
            }
            a = t;
        }
        None
    }
    fn ground(&self, p: Vec3) -> f32 {
        self.height.map_or(0.0, |h| {
            let y = h.at(p.x, p.z);
            if p.y < y && h.gap(p) { f32::MIN } else { y }
        })
    }
    fn slope(&self, p: Vec3) -> Vec3 {
        self.height.map_or(Vec3::Y, |h| h.normal(p.x, p.z))
    }
    /// Steckt eine kleine Kugel in etwas? Dann der nächste Ort draußen und die Richtung dorthin. Nur von außen: Wer
    /// schon tief in einem Netz steckt, findet nicht heraus.
    pub fn outside(&self, p: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
        let low = self.ground(p) + radius;
        if p.y < low {
            return Some((p.with_y(low), self.slope(p)));
        }
        let (far, at, inside) = self.nearest(p, radius)?;
        let d = if inside { at - p } else { p - at };
        let n = d.try_normalize()?;
        (inside || far < radius).then(|| (at + n * radius, n))
    }
    /// Nächste feste Fläche höchstens `max` entfernt: Abstand, Punkt darauf, und ob `p` in ihr steckt
    pub fn nearest(&self, p: Vec3, max: f32) -> Option<(f32, Vec3, bool)> {
        let q = self.phys.w.query_pipeline_with_filter(self.filter());
        let (_, at) = q.project_point(v(p), max, false)?;
        let to = g(at.point);
        Some((to.distance(p), to, at.is_inside))
    }
    /// Ist hier Platz für eine Kugel?
    pub fn free(&self, mid: Vec3, radius: f32) -> bool {
        let q = self.phys.w.query_pipeline_with_filter(self.filter());
        mid.y - radius > self.ground(mid)
            && q.intersect_shape(pose(mid, Quat::IDENTITY), &Ball::new(radius)).next().is_none()
    }
    /// Passt der Körper hierher?
    pub fn holds(&self, b: &Blob, mid: Vec3) -> bool {
        let q = self.phys.w.query_pipeline_with_filter(self.filter());
        let low = mid.y - b.half.y.abs() - b.radius;
        low > self.ground(mid) - 0.03 && q.intersect_shape(b.at(mid), &b.shape(0.02)).next().is_none()
    }
    /// Erstes Hindernis auf dem Weg eines Körpers: Strecke und Normale
    pub fn sweep(&self, b: &Blob, mid: Vec3, way: Vec3) -> Option<(f32, Vec3, u32)> {
        let len = way.length();
        if len < 1e-6 || !len.is_finite() {
            return None;
        }
        let q = self.phys.w.query_pipeline_with_filter(self.filter());
        let o = ShapeCastOptions {
            max_time_of_impact: len,
            target_distance: 0.01,
            stop_at_penetration: false,
            compute_impact_geometry_on_penetration: true,
        };
        q.cast_shape(&b.at(mid), v(way / len), &b.shape(0.0), o)
            .map(|(c, h)| (h.time_of_impact, g(h.normal1), self.phys.w.colliders[c].user_data as u32))
    }
    /// Durch den Raum schieben und an allem entlanggleiten, auch am Gelände. Gibt den Ort und die letzte Normale zurück.
    pub fn drift(&self, b: &Blob, mid: Vec3, way: Vec3) -> (Vec3, Option<Vec3>) {
        let (mut at, mut rest, mut hit) = (mid, way, None);
        for _ in 0..4 {
            if rest.length_squared() < 1e-10 {
                break;
            }
            let Some((d, n, _)) = self.sweep(b, at, rest) else {
                at += rest;
                break;
            };
            let step = rest.normalize() * d;
            at += step + n * 1e-4;
            rest -= step;
            rest -= n * rest.dot(n).min(0.0);
            // In einer Ecke nicht zittern
            if hit.is_some_and(|m: Vec3| rest.dot(m) < -1e-6) {
                hit = Some(n);
                break;
            }
            hit = Some(n);
        }
        let low = self.ground(at) + b.half.y.abs() + b.radius;
        if at.y < low {
            (at.y, hit) = (low, Some(self.slope(at)));
        }
        (at, hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phys::tests::boxed;
    #[test]
    fn bodies_slide_in_any_direction() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(0.0, 5.0, 0.0), Vec3::new(3.0, 0.5, 3.0));
        p.step(0.016, |_, _, _| {});
        let t = Touch { phys: &p, height: None, own: 0 };
        let b = Blob { half: Vec3::X * 0.5, radius: 0.2 };
        let mut at = Vec3::new(0.0, 3.0, 0.0);
        for _ in 0..60 {
            at = t.drift(&b, at, Vec3::new(0.01, 0.05, 0.0)).0;
        }
        assert!((at.y - 4.29).abs() < 0.02 && at.x > 0.5, "{at}");
        let (low, n) = t.drift(&b, Vec3::new(0.0, 1.0, 0.0), Vec3::NEG_Y * 3.0);
        assert!((low.y - 0.2).abs() < 1e-3 && n == Some(Vec3::Y));
        assert!(!t.free(Vec3::Y * 5.0, 0.1) && t.free(Vec3::Y * 3.0, 0.1) && !t.free(Vec3::Y * 0.05, 0.1));
        assert_eq!(t.ray(Vec3::Y * 3.0, Vec3::Y, 9.0).unwrap().normal, Vec3::NEG_Y);
        // Ohne Höhenkarte ist der Boden eben und liegt bei 0
        assert!((t.ray(Vec3::Y * 3.0, Vec3::NEG_Y, 9.0).unwrap().dist - 3.0).abs() < 1e-2);
    }
}
