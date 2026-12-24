//! Alles Feste als Dreiecke, für das Netz der Wege. Wer zuhört, erfährt auch, wo sich etwas geändert hat.
use super::{Phys, Stone, ask::Ask};
use crate::scene::ColliderDesc;
use glam::{Quat, Vec3};
use rapier3d::{
    parry::{
        bounding_volume::Aabb,
        query::QueryDispatcher,
        shape::{Cuboid, TypedShape},
    },
    prelude::*,
};

/// Fester Körper an seinem Ort. Kopieren kostet nichts, die Form ist geteilt
#[derive(Clone)]
pub struct Rock {
    pub id: u32,
    pub low: Vec3,
    pub high: Vec3,
    shape: SharedShape,
    at: Pose,
}
/// Änderung an einem festen Körper: Ding und der Raum, den er einnahm oder einnimmt
pub type Moving = (u32, Vec3, Vec3);

fn bounds(b: &Aabb) -> (Vec3, Vec3) {
    (super::g(b.mins), super::g(b.maxs))
}
impl Rock {
    pub(super) fn of(id: u32, c: &Collider) -> Self {
        let (low, high) = bounds(&c.compute_aabb());
        Self { id, low, high, shape: c.shared_shape().clone(), at: *c.position() }
    }
    /// Dreiecke, die in diesen Quader reichen
    pub fn tris(&self, low: Vec3, high: Vec3, out: &mut Vec<[Vec3; 3]>) {
        let put = |t: [V; 3], out: &mut Vec<[Vec3; 3]>| {
            let t = t.map(|p| super::g(self.at * p));
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            if lo.cmple(high).all() && hi.cmpge(low).all() {
                out.push(t);
            }
        };
        let mesh = |(p, i): (Vec<V>, Vec<[u32; 3]>), out: &mut Vec<[Vec3; 3]>| {
            i.iter().for_each(|t| put(t.map(|k| p[k as usize]), out));
        };
        if let Some(m) = Stone::of(&*self.shape) {
            let mut hit: Vec<u32> = m.near(&self.within(low, high)).collect();
            hit.sort_unstable();
            for k in hit {
                let t = m.triangle(k);
                put([t.a, t.b, t.c], out);
            }
            return;
        }
        match self.shape.as_typed_shape() {
            TypedShape::Cuboid(s) => mesh(s.to_trimesh(), out),
            TypedShape::Ball(s) => mesh(s.to_trimesh(12, 8), out),
            TypedShape::Capsule(s) => mesh(s.to_trimesh(12, 4), out),
            TypedShape::ConvexPolyhedron(s) => mesh(s.to_trimesh(), out),
            TypedShape::Cylinder(s) => mesh(s.to_trimesh(16), out),
            TypedShape::TriMesh(m) => {
                let mut hit: Vec<u32> = m.bvh().intersect_aabb(&self.within(low, high)).collect();
                hit.sort_unstable();
                hit.iter().for_each(|i| {
                    let t = m.triangle(*i);
                    put([t.a, t.b, t.c], out);
                });
            }
            _ => {}
        }
    }
    /// Ein Quader der Welt, vom Körper aus gesehen
    fn within(&self, low: Vec3, high: Vec3) -> Aabb {
        Aabb::new(super::v(low), super::v(high)).transform_by(&self.at.inverse())
    }
    /// Berührt dieser Würfel den Körper?
    pub fn meets(&self, mid: Vec3, half: f32) -> bool {
        if (mid + half).cmplt(self.low).any() || (mid - half).cmpgt(self.high).any() {
            return false;
        }
        let cube = Cuboid::new(V::splat(half));
        let at = super::pose(mid, glam::Quat::IDENTITY);
        Ask.intersection_test(&self.at.inv_mul(&at), &*self.shape, &cube).map_or(true, |i| i.intersecting)
    }
}
type V = rapier3d::math::Vector;

/// Ein Körper, den es in der Welt gerade nicht gibt
pub fn mold(d: &ColliderDesc, mesh: Option<&super::Faces>, p: Vec3, q: Quat, scale: Vec3) -> Option<Rock> {
    let shape = super::shape::builder(d, scale, mesh).ok()??.shape;
    let at = super::pose(p + q * (d.offset * scale), q);
    let (low, high) = bounds(&shape.compute_aabb(&at));
    Some(Rock { id: u32::MAX, low, high, shape, at })
}

impl Phys {
    /// Alle festen Körper, nach Nummer geordnet
    pub fn rocks(&self) -> Vec<Rock> {
        let mut all: Vec<Rock> = self.fixed.keys().filter_map(|id| self.rock(*id)).collect();
        all.sort_unstable_by_key(|r| r.id);
        all.extend(self.ruin_rocks());
        all.extend(self.heap_rocks());
        all
    }
    pub fn rock(&self, id: u32) -> Option<Rock> {
        Some(Rock::of(id, self.w.colliders.get(*self.fixed.get(&id)?)?))
    }
    /// Ab jetzt merken, wo sich Festes ändert
    pub fn listen(&mut self) {
        self.stirred.get_or_insert_default();
    }
    pub fn take_touched(&mut self) -> Vec<Moving> {
        self.stirred.as_mut().map(std::mem::take).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::boxed;
    use super::*;
    #[test]
    fn changes_are_told() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::ZERO, Vec3::ONE);
        p.listen();
        boxed(&mut p, 2, Vec3::X * 5.0, Vec3::ONE);
        p.remove(1);
        let t = p.take_touched();
        assert_eq!((t.len(), t[0].0, t[1].0), (2, 2, 1));
        assert_eq!((t[0].1, t[0].2), (Vec3::new(4.0, -1.0, -1.0), Vec3::new(6.0, 1.0, 1.0)));
        let mut tris = vec![];
        p.rocks()[0].tris(Vec3::splat(-9.0), Vec3::splat(9.0), &mut tris);
        // Zwölf Dreiecke, alle zeigen nach außen
        let out = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).dot(t[0] - Vec3::X * 5.0) > 0.0;
        assert!(tris.len() == 12 && tris.iter().all(out));
    }
}
