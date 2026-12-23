//! Ein Modell als Hindernis, das oft und in verschiedenen Größen dasteht: Seine Dreiecke und ihr Suchbaum liegen nur
//! einmal im Speicher. Gefragt wird in der Größe des Modells: Statt des Steins wächst oder schrumpft die Frage.
use super::V;
use glam::Vec3;
use rapier3d::{
    parry::{
        bounding_volume::BoundingSphere,
        mass_properties::MassProperties,
        query::{Contact, PointProjection, PointQuery, Ray, RayCast, RayIntersection},
        shape::{Ball, Capsule, CompositeShape, Cuboid, FeatureId, Shape, ShapeType, SubShapeId, Triangle, TypedShape},
    },
    prelude::*,
};
use std::sync::{Arc, OnceLock};

pub struct Stone {
    mesh: Arc<TriMesh>,
    /// So viel größer als sein Modell
    size: f32,
    /// Eigene Dreiecke in wirklicher Größe, nur für Fragen, die sich nicht umrechnen lassen
    own: OnceLock<TriMesh>,
}
impl Stone {
    /// Form eines Modells in dieser Größe. Nur wer verzerrt ist, braucht eigene Dreiecke
    pub fn shape(mesh: &Arc<TriMesh>, scale: Vec3) -> SharedShape {
        let even = scale.x > 0.0 && scale.x == scale.y && scale.x == scale.z;
        if even {
            return SharedShape::new(Self::new(mesh.clone(), scale.x));
        }
        SharedShape::new((**mesh).clone().scaled(super::v(scale)))
    }
    fn new(mesh: Arc<TriMesh>, size: f32) -> Self {
        Self { mesh, size, own: OnceLock::new() }
    }
    pub fn of(s: &dyn Shape) -> Option<&Self> {
        s.as_shape::<Self>()
    }
    fn own(&self) -> &TriMesh {
        self.own.get_or_init(|| (*self.mesh).clone().scaled(V::splat(self.size)))
    }
    pub(super) fn mesh(&self) -> &TriMesh {
        &self.mesh
    }
    pub(super) fn size(&self) -> f32 {
        self.size
    }
    pub fn triangle(&self, k: u32) -> Triangle {
        let t = self.mesh.triangle(k);
        Triangle::new(t.a * self.size, t.b * self.size, t.c * self.size)
    }
    /// Nummern der Dreiecke, deren Quader in diesen reichen
    pub fn near(&self, b: &Aabb) -> impl Iterator<Item = u32> {
        let k = 1.0 / self.size;
        let b = Aabb::new(b.mins * k, b.maxs * k);
        self.mesh.bvh().intersect_aabb(&b).collect::<Vec<_>>().into_iter()
    }
    /// Die Form des anderen so viel kleiner, wie der Stein größer ist als sein Modell
    pub(super) fn shrunk<T>(&self, other: &dyn Shape, f: impl FnOnce(&dyn Shape) -> T) -> Option<T> {
        let k = 1.0 / self.size;
        if k == 1.0 {
            return Some(f(other));
        }
        Some(if let Some(c) = other.as_capsule() {
            f(&Capsule::new(c.segment.a * k, c.segment.b * k, c.radius * k))
        } else if let Some(b) = other.as_ball() {
            f(&Ball::new(b.radius * k))
        } else if let Some(c) = other.as_cuboid() {
            f(&Cuboid::new(c.half_extents * k))
        } else {
            f(&*other.scale_dyn(V::splat(k), 8)?)
        })
    }
    fn ray(&self, r: &Ray) -> Ray {
        Ray::new(r.origin / self.size, r.dir / self.size)
    }
    fn grow(&self, p: PointProjection) -> PointProjection {
        PointProjection { point: p.point * self.size, ..p }
    }
    pub(super) fn grow_contact(&self, c: Contact) -> Contact {
        Contact { point1: c.point1 * self.size, point2: c.point2 * self.size, dist: c.dist * self.size, ..c }
    }
}

// Entlang eines Strahls zählt die Zeit, und die bleibt gleich, wenn Anfang und Richtung zugleich schrumpfen
impl RayCast for Stone {
    fn cast_local_ray(&self, r: &Ray, max: f32, solid: bool) -> Option<f32> {
        self.mesh.cast_local_ray(&self.ray(r), max, solid)
    }
    fn cast_local_ray_and_get_normal(&self, r: &Ray, max: f32, solid: bool) -> Option<RayIntersection> {
        self.mesh.cast_local_ray_and_get_normal(&self.ray(r), max, solid)
    }
}
impl PointQuery for Stone {
    fn project_local_point(&self, p: V, solid: bool) -> PointProjection {
        self.grow(self.mesh.project_local_point(p / self.size, solid))
    }
    fn project_local_point_and_get_feature(&self, p: V) -> (PointProjection, FeatureId) {
        let (p, f) = self.mesh.project_local_point_and_get_feature(p / self.size);
        (self.grow(p), f)
    }
    fn contains_local_point(&self, p: V) -> bool {
        self.mesh.contains_local_point(p / self.size)
    }
    fn project_local_point_with_max_dist(&self, p: V, solid: bool, max: f32) -> Option<PointProjection> {
        let p = self.mesh.project_local_point_with_max_dist(p / self.size, solid, max / self.size)?;
        Some(self.grow(p))
    }
}
impl Shape for Stone {
    fn compute_local_aabb(&self) -> Aabb {
        let b = self.mesh.local_aabb();
        Aabb::new(b.mins * self.size, b.maxs * self.size)
    }
    fn compute_local_bounding_sphere(&self) -> BoundingSphere {
        let s = self.mesh.local_bounding_sphere();
        BoundingSphere::new(s.center * self.size, s.radius * self.size)
    }
    fn clone_dyn(&self) -> Box<dyn Shape> {
        Box::new(Self::new(self.mesh.clone(), self.size))
    }
    fn scale_dyn(&self, scale: V, _: u32) -> Option<Box<dyn Shape>> {
        Some(Box::new((*self.mesh).clone().scaled(scale * self.size)))
    }
    /// Steht fest, wiegt also nichts
    fn mass_properties(&self, _: f32) -> MassProperties {
        MassProperties::default()
    }
    fn shape_type(&self) -> ShapeType {
        ShapeType::Custom
    }
    fn as_typed_shape(&self) -> TypedShape<'_> {
        TypedShape::Custom(self)
    }
    fn ccd_thickness(&self) -> f32 {
        0.0
    }
    fn ccd_angular_thickness(&self) -> f32 {
        std::f32::consts::FRAC_PI_4
    }
    fn feature_normal_at_point(&self, k: SubShapeId, _: FeatureId, _: V) -> Option<V> {
        self.mesh.triangle_normal(k)
    }
    fn as_composite_shape(&self) -> Option<&(dyn CompositeShape + Sync)> {
        Some(self.own())
    }
}

#[cfg(test)]
#[path = "stone_tests.rs"]
mod tests;
