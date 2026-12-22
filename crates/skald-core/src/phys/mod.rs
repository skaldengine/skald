//! Körper und Kollisionen. Boden kommt aus der Höhenkarte, alles andere aus einfachen Formen.
mod cast;
mod float;
mod segment;
mod shape;
mod solid;

pub use cast::Hit;
pub use segment::seg_seg;
pub use solid::Solid;

use crate::{assets::Height, scene::ColliderDesc};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use rapier3d::{parry::utils::Array2, prelude::*};
use std::collections::{BTreeMap, HashMap};

type V = rapier3d::math::Vector;
fn v(a: Vec3) -> V {
    V::new(a.x, a.y, a.z)
}
fn g(a: V) -> Vec3 {
    Vec3::new(a.x, a.y, a.z)
}
fn pose(p: Vec3, q: Quat) -> Pose {
    Pose::from_parts(v(p), rapier3d::math::Rotation::from_xyzw(q.x, q.y, q.z, q.w))
}

#[derive(Default)]
pub struct Phys {
    pub w: PhysicsWorld,
    /// Geordnet, damit jeder Lauf gleich rechnet
    bodies: BTreeMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    /// Dreiecke der Modelle, deren Dinge `shape = "mesh"` haben
    pub meshes: HashMap<String, TriMesh>,
}

/// Gruppe eines Körpers und die Gruppen, mit denen er zusammenstößt:
/// 1 = feste Dinge, 2 = Boden, 3 = lose Teile, 4 = Figuren und Sehstrahlen
fn group(own: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(own, with, InteractionTestMode::And)
}

impl Phys {
    /// Boden im Umkreis der Mitte als Kollisionsfläche für lose Teile.
    pub fn terrain(&mut self, h: &Height, half: f32) {
        let n = 129;
        let step = 2.0 * half / (n - 1) as f32;
        let mut a = Array2::zeros(n, n);
        for i in 0..n {
            for j in 0..n {
                // Zeilen laufen entlang z, Spalten entlang x
                a[(i, j)] = h.at(-half + j as f32 * step, -half + i as f32 * step);
            }
        }
        let c = ColliderBuilder::heightfield(a, V::new(2.0 * half, 1.0, 2.0 * half))
            .friction(0.9)
            .collision_groups(group(Group::GROUP_2, Group::GROUP_3));
        self.w.insert_collider(c, None);
    }
    pub fn fixed(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) -> Result<()> {
        if let Some(b) = shape::builder(d, scale, self.meshes.get(model))? {
            let b = b
                .position(pose(p + q * (d.offset * scale), q))
                .user_data(id as u128)
                .collision_groups(group(Group::GROUP_1, Group::ALL));
            self.fixed.insert(id, self.w.insert_collider(b, None));
        }
        Ok(())
    }
    /// Festen Körper an die neue Lage und Größe seines Dings setzen.
    pub fn place(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) {
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get_mut(*h))
            && let Ok(Some(b)) = shape::builder(d, scale, self.meshes.get(model))
        {
            c.set_position(pose(p + q * (d.offset * scale), q));
            c.set_shape(b.shape);
        }
    }
    pub fn dynamic(&mut self, id: u32, d: &ColliderDesc, p: Vec3, q: Quat, scale: Vec3, mass: f32) -> Result<()> {
        ensure!(
            d.shape != "mesh",
            "a loose body cannot use the collider shape 'mesh', give it a box, sphere, capsule or cylinder"
        );
        if let Some(b) = shape::builder(d, scale, None)? {
            let body = RigidBodyBuilder::dynamic()
                .pose(pose(p, q))
                .linear_damping(0.15)
                .angular_damping(0.4)
                .user_data(id as u128);
            let shape = b
                .translation(v(d.offset * scale))
                .mass(mass)
                .restitution(0.18)
                .user_data(id as u128)
                .collision_groups(group(Group::GROUP_3, Group::ALL));
            let (h, _) = self.w.insert(body, shape);
            self.bodies.insert(id, h);
        }
        Ok(())
    }
    pub fn remove(&mut self, id: u32) {
        if let Some(h) = self.bodies.remove(&id) {
            self.w.remove_body(h);
        }
        if let Some(h) = self.fixed.remove(&id) {
            self.w.remove_collider(h);
        }
    }
    pub fn impulse(&mut self, id: u32, dv: Vec3, spin: Vec3) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            let (l, a) = (g(b.linvel()) + dv, g(b.angvel()) + spin);
            b.set_linvel(v(l), true);
            b.set_angvel(v(a), true);
        }
    }
    /// Lose Teile bewegen. Meldet neue Lagen.
    pub fn step(&mut self, dt: f32, mut f: impl FnMut(u32, Vec3, Quat)) {
        if self.bodies.is_empty() {
            // Suchbaum für Sehstrahlen und Figuren trotzdem aktuell halten
            self.w.detect_collisions(&(), &());
            return;
        }
        self.w.integration_parameters.dt = dt.max(1e-4);
        self.w.step();
        for (id, h) in &self.bodies {
            let b = &self.w.bodies[*h];
            let (p, r) = (b.translation(), b.rotation());
            f(*id, g(p), Quat::from_xyzw(r.x, r.y, r.z, r.w));
        }
    }
    pub fn count(&self) -> (usize, usize) {
        (self.bodies.len(), self.w.colliders.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terrain_matches_height_map() {
        let n = 65;
        let h = Height::new(n, -32.0, 1.0, (0..n * n).map(|k| (k / n) as f32 * 0.05).collect());
        let mut p = Phys::default();
        p.terrain(&h, 30.0);
        p.dynamic(
            5,
            &ColliderDesc { shape: "sphere".into(), size: vec![0.2], offset: Vec3::ZERO },
            Vec3::new(10.0, h.at(10.0, -8.0) + 1.0, -8.0),
            Quat::IDENTITY,
            Vec3::ONE,
            1.0,
        )
        .unwrap();
        let mut y = Vec3::ZERO;
        for _ in 0..90 {
            p.step(1.0 / 60.0, |_, q, _| y = q);
        }
        assert!((y.y - h.at(y.x, y.z) - 0.2).abs() < 0.05, "{y} {}", h.at(y.x, y.z));
    }
}
