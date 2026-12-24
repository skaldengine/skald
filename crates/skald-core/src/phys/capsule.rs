//! Figuren als Kapsel durch die Welt schieben: an Wänden entlang, unter Decken, von Kanten herunter.
use super::{Moved, Phys, ask::Ask, g, layer::*, pose, v};
use glam::{Quat, Vec3};
use rapier3d::{
    parry::{
        query::{QueryDispatcher, ShapeCastOptions},
        shape::{Capsule, Shape},
    },
    prelude::*,
};

/// So viel Luft bleibt zu jedem Hindernis
const GAP: f32 = 0.02;

/// Umriss einer Figur in Metern. Unter `foot` stößt sie nirgends an, darüber hebt sie der Boden.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// Ihr eigenes Ding, dessen Körper nicht zählt
    pub id: u32,
    pub radius: f32,
    pub height: f32,
    pub foot: f32,
}
impl Build {
    fn half(&self) -> f32 {
        ((self.height - self.foot) * 0.5 - self.radius).max(0.05)
    }
    fn shape(&self, slim: f32) -> Capsule {
        Capsule::new_y(self.half(), self.radius - slim)
    }
    fn at(&self, feet: Vec3) -> Pose {
        pose(feet + Vec3::Y * (self.foot + self.half() + self.radius), Quat::IDENTITY)
    }
}
/// Ein fester Körper, der in diesem Bild umzog, und wie weit er reicht
pub struct Pusher {
    id: u32,
    handle: ColliderHandle,
    reach: Aabb,
}

impl Phys {
    /// Erstes Hindernis auf dem Weg: Strecke bis dorthin und seine Normale
    pub(super) fn sweep(&self, b: &Build, feet: Vec3, way: Vec3) -> Option<(f32, Vec3, ColliderHandle)> {
        let len = way.length();
        // Kein Weg oder keine Zahl: Es gibt keine Richtung, in die etwas liegen könnte
        if len < 1e-9 || !len.is_finite() {
            return None;
        }
        let q = self.w.query_pipeline_with_filter(Self::solid(self.fixed.get(&b.id).copied()));
        let o = ShapeCastOptions {
            max_time_of_impact: len,
            target_distance: GAP,
            stop_at_penetration: false,
            compute_impact_geometry_on_penetration: true,
        };
        q.cast_shape(&b.at(feet), v(way / len), &b.shape(0.0), o).map(|(c, h)| (h.time_of_impact, g(h.normal1), c))
    }
    /// Waagrecht verschieben und an Hindernissen entlanggleiten. Zwei Wände zugleich halten auf, statt zu zittern.
    pub fn slide(&self, b: &Build, feet: Vec3, mv: Vec3) -> Vec3 {
        let (mut at, mut rest) = (feet, Vec3::new(mv.x, 0.0, mv.z));
        let mut wall: Option<Vec3> = None;
        for _ in 0..5 {
            if rest.length_squared() < 1e-10 {
                break;
            }
            let Some((d, n, _)) = self.sweep(b, at, rest) else {
                at += rest;
                break;
            };
            let step = rest.normalize() * d;
            at += step;
            rest -= step;
            let side = Vec3::new(n.x, 0.0, n.z);
            if n.y > 0.6 {
                // Sanfte Schräge vor der Brust: darüber hinweg, den Rest macht der Boden
                at.y += rest.length() * side.length() / n.y + 1e-3;
                continue;
            }
            // Fast waagrechte Decke: kein Weg zur Seite, also anhalten
            let n = side.normalize_or(-rest.normalize());
            rest -= n * rest.dot(n).min(0.0);
            if let Some(w) = wall
                && rest.dot(w) < -1e-6
            {
                break;
            }
            at += n * 1e-4;
            wall = Some(n);
        }
        Vec3::new(at.x, feet.y, at.z)
    }
    /// So weit kommt die Figur nach oben, bis ihr Kopf anstößt
    pub fn headroom(&self, b: &Build, feet: Vec3, up: f32) -> f32 {
        self.sweep(b, feet, Vec3::Y * up).filter(|h| h.1.y < -0.1).map_or(up, |h| h.0)
    }
    /// Fallend mit dem Leib auf einer Kante: wie tief es noch geht und wohin sie abrutscht
    pub fn edge(&self, b: &Build, feet: Vec3, down: f32) -> Option<(f32, Vec3)> {
        // An einer glatten Wand entlang fällt sie einfach weiter
        let (d, n, _) = self.sweep(b, feet, Vec3::NEG_Y * down).filter(|h| h.1.y > 0.15)?;
        Some((d, Vec3::new(n.x, 0.0, n.z).normalize_or_zero()))
    }
    /// Passt sie hierher, ohne in etwas zu stecken?
    pub fn fits(&self, b: &Build, feet: Vec3) -> bool {
        let q = self.w.query_pipeline_with_filter(Self::solid(self.fixed.get(&b.id).copied()));
        q.intersect_shape(b.at(feet), &b.shape(0.03)).next().is_none()
    }
    /// Was in diesem Bild umzog. Einmal je Bild, damit nicht jede Figur jede Hülle vermisst
    pub fn pushers(&self) -> Vec<Pusher> {
        let of = |m: &Moved| {
            let reach = self.w.colliders.get(m.handle)?.compute_aabb();
            Some(Pusher { id: m.id, handle: m.handle, reach })
        };
        self.moved.iter().filter_map(of).collect()
    }
    /// Körper, die in diesem Bild umgezogen sind, schieben die Figur vor sich her. Gibt den Weg hinaus zurück.
    pub fn shove(&self, b: &Build, feet: Vec3, by: &[Pusher]) -> Vec3 {
        let (shape, at) = (b.shape(0.0), b.at(feet));
        let mine = shape.compute_aabb(&at);
        let near = by.iter().filter(|p| p.id != b.id && p.reach.intersects(&mine));
        let fixed = near.filter_map(|p| Some((p.handle, self.w.colliders.get(p.handle)?)));
        let f = QueryFilter::only_dynamic().groups(group(FEEL, FIRM));
        let q = self.w.query_pipeline_with_filter(f);
        self.push_out(b, feet, fixed.chain(q.intersect_shape(at, &shape)))
    }
    /// Steckt sie in etwas fest, weil ein Skript sie dorthin gesetzt hat: Weg hinaus, höchstens 10 cm je Bild
    pub fn free(&self, b: &Build, feet: Vec3) -> Vec3 {
        if self.fits(b, feet) {
            return Vec3::ZERO;
        }
        let q = self.w.query_pipeline_with_filter(Self::solid(self.fixed.get(&b.id).copied()));
        self.push_out(b, feet, q.intersect_shape(b.at(feet), &b.shape(0.0))).clamp_length_max(0.1)
    }
    fn push_out<'a>(&self, b: &Build, feet: Vec3, from: impl Iterator<Item = (ColliderHandle, &'a Collider)>) -> Vec3 {
        let (shape, at) = (b.shape(0.0), b.at(feet));
        let mut out = Vec3::ZERO;
        // Die Reihenfolge aus dem Suchbaum ist nicht verlässlich, die der Nummern schon
        let mut from: Vec<_> = from.collect();
        from.sort_by_key(|(h, _)| h.into_raw_parts());
        for (_, c) in from {
            if !c.compute_aabb().intersects(&shape.compute_aabb(&at)) {
                continue;
            }
            if let Ok(Some(k)) = Ask.contact(&at.inv_mul(c.position()), &shape, c.shape(), 0.0) {
                let n = -g(at.rotation * k.normal1);
                out += Vec3::new(n.x, 0.0, n.z).normalize_or_zero() * (GAP - k.dist);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phys::tests::boxed;
    const MAN: Build = Build { id: 0, radius: 0.3, height: 1.8, foot: 0.37 };
    #[test]
    fn walls_stop_and_slide() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.5, 2.0, 5.0));
        p.step(0.016, |_, _, _| {});
        let mut at = Vec3::ZERO;
        for _ in 0..100 {
            at = p.slide(&MAN, at, Vec3::new(0.05, 0.0, 0.02));
        }
        assert!(at.x < 1.25 && at.z > 1.5, "{at}");
        assert_eq!(p.ray(Vec3::new(0.0, 1.0, 0.0), Vec3::X, 9.0, None).unwrap().entity, 1);
        // Auch ein riesiger Schritt bleibt vor der Wand
        assert!(p.slide(&MAN, Vec3::ZERO, Vec3::X * 30.0).x < 1.25);
    }
    #[test]
    fn corners_hold_still() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(1.0, 1.0, 0.0), Vec3::new(0.5, 1.0, 5.0));
        boxed(&mut p, 2, Vec3::new(0.0, 1.0, 1.0), Vec3::new(5.0, 1.0, 0.5));
        p.step(0.016, |_, _, _| {});
        let mut at = Vec3::ZERO;
        let mut last = at;
        for k in 0..60 {
            last = at;
            at = p.slide(&MAN, at, Vec3::new(0.06, 0.0, 0.05));
            assert!(at.x < 0.21 && at.z < 0.21, "{k}: {at}");
        }
        assert!(at.distance(last) < 1e-3);
    }
}
