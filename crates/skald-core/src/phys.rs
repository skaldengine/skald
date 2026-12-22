//! Körper, Kollisionen und Sehstrahlen. Boden kommt aus der Höhenkarte, alles andere aus einfachen Formen.
use crate::{assets::Height, scene::ColliderDesc};
use anyhow::{Context, Result, bail, ensure};
use glam::{Quat, Vec3};
use rapier3d::{
    control::{CharacterLength, KinematicCharacterController},
    parry::{query::Ray, utils::Array2},
    prelude::*,
};
use std::collections::HashMap;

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

pub struct Hit {
    pub entity: u32,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
}
#[derive(Default)]
pub struct Phys {
    pub w: PhysicsWorld,
    bodies: HashMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    /// Dreiecke der Modelle, deren Dinge `shape = "mesh"` haben
    pub meshes: HashMap<String, TriMesh>,
}

fn builder(d: &ColliderDesc, scale: Vec3, mesh: Option<&TriMesh>) -> Result<Option<ColliderBuilder>> {
    let s = &d.size;
    let n = |k: usize| -> Result<()> {
        ensure!(s.len() == k, "collider '{}' needs {k} values in size, it has {}", d.shape, s.len());
        Ok(())
    };
    let r = scale.x.max(scale.z);
    let b = match d.shape.as_str() {
        "none" => return Ok(None),
        "box" => {
            n(3)?;
            ColliderBuilder::cuboid(s[0] * scale.x, s[1] * scale.y, s[2] * scale.z)
        }
        "sphere" => {
            n(1)?;
            ColliderBuilder::ball(s[0] * scale.max_element())
        }
        "capsule" => {
            n(2)?;
            ColliderBuilder::capsule_y(s[1] * scale.y, s[0] * r)
        }
        "cylinder" => {
            n(2)?;
            ColliderBuilder::cylinder(s[1] * scale.y, s[0] * r)
        }
        "mesh" => {
            n(0)?;
            let m = mesh.context(
                "collider shape 'mesh' only works for entities with a model that are listed in the scene file",
            )?;
            ColliderBuilder::new(SharedShape::new(m.clone().scaled(v(scale))))
        }
        x => bail!("unknown collider shape '{x}'. Allowed: box, sphere, capsule, cylinder, mesh, none"),
    };
    Ok(Some(b.friction(0.8)))
}

impl Phys {
    pub fn add_mesh(&mut self, name: &str, t: &[[Vec3; 3]]) -> Result<()> {
        let i = (0..t.len() as u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect();
        self.meshes.insert(
            name.into(),
            TriMesh::new(t.iter().flatten().map(|p| v(*p)).collect(), i)
                .map_err(|e| anyhow::anyhow!("model '{name}' cannot be a collider: {e}"))?,
        );
        Ok(())
    }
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
            .collision_groups(InteractionGroups::new(Group::GROUP_2, Group::GROUP_3, InteractionTestMode::And));
        self.w.insert_collider(c, None);
    }
    pub fn fixed(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) -> Result<()> {
        if let Some(b) = builder(d, scale, self.meshes.get(model))? {
            let h = self.w.insert_collider(
                b.position(pose(p + q * (d.offset * scale), q))
                    .user_data(id as u128)
                    .collision_groups(InteractionGroups::new(Group::GROUP_1, Group::ALL, InteractionTestMode::And)),
                None,
            );
            self.fixed.insert(id, h);
        }
        Ok(())
    }
    /// Festen Körper an die neue Lage und Größe seines Dings setzen.
    pub fn place(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) {
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get_mut(*h))
            && let Ok(Some(b)) = builder(d, scale, self.meshes.get(model))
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
        if let Some(b) = builder(d, scale, None)? {
            let body = RigidBodyBuilder::dynamic()
                .pose(pose(p, q))
                .linear_damping(0.15)
                .angular_damping(0.4)
                .user_data(id as u128);
            let (h, _) = self.w.insert(
                body,
                b.translation(v(d.offset * scale))
                    .mass(mass)
                    .restitution(0.18)
                    .user_data(id as u128)
                    .collision_groups(InteractionGroups::new(Group::GROUP_3, Group::ALL, InteractionTestMode::And)),
            );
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
    /// Auftrieb und Strömung für lose Teile im Wasser. Ob etwas schwimmt, entscheiden seine Masse und seine Form.
    pub fn float(&mut self, dt: f32, water: &dyn Fn(f32, f32) -> Option<Vec3>, time: f32, drops: &mut Vec<[f32; 4]>) {
        for (id, h) in &self.bodies {
            let Some(b) = self.w.bodies.get_mut(*h) else { continue };
            let p = g(b.translation());
            let Some(w) = water(p.x, p.z) else { continue };
            let Some(c) = b.colliders().first().and_then(|c| self.w.colliders.get(*c)) else { continue };
            let bb = c.compute_aabb();
            let (lo, hi) = (bb.mins.y, bb.maxs.y);
            let level = w.y + 0.025 * (time * 1.3 + *id as f32 + p.x * 0.6).sin();
            let sub = ((level - lo) / (hi - lo).max(1e-3)).clamp(0.0, 1.0);
            if sub <= 0.0 {
                continue;
            }
            let light = 1000.0 * c.volume() / b.mass().max(1e-3);
            let old = g(b.linvel());
            let mut v0 = old + Vec3::Y * 9.81 * sub * light.min(6.0) * dt;
            let k = 1.0 - (-2.4 * sub * dt).exp();
            v0 += (Vec3::new(w.x, 0.0, w.z) - v0) * k;
            let spin = g(b.angvel()) * (1.0 - (1.0 - (-1.6 * sub * dt).exp()));
            b.set_linvel(v(v0), true);
            b.set_angvel(v(spin), true);
            if sub < 0.98 {
                let r = ((bb.maxs.x - bb.mins.x + bb.maxs.z - bb.mins.z) * 0.25).clamp(0.08, 2.0);
                drops.push([
                    p.x,
                    p.z,
                    r,
                    (old.y * 0.02).clamp(-0.12, 0.06) + 0.004 * (old - Vec3::new(w.x, old.y, w.z)).length().min(3.0),
                ]);
            }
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
    /// Figur als Kapsel verschieben, an Hindernissen entlanggleiten. Ihr eigener collider zählt nicht.
    pub fn slide(&self, id: u32, pos: Vec3, radius: f32, height: f32, mv: Vec3, dt: f32) -> Vec3 {
        if mv.length_squared() < 1e-10 {
            return pos;
        }
        let c = KinematicCharacterController {
            offset: CharacterLength::Absolute(0.02),
            snap_to_ground: None,
            max_slope_climb_angle: 0.9,
            ..Default::default()
        };
        // Kapsel beginnt über dem Boden: kleine Steine zählen nicht als Hindernis
        let foot = 0.35f32.min(height * 0.25);
        let half = ((height - foot) * 0.5 - radius).max(0.05);
        let sh = SharedShape::capsule_y(half, radius);
        let at = pos + Vec3::Y * (foot + half + radius);
        let mut f = QueryFilter::only_fixed().groups(InteractionGroups::new(
            Group::GROUP_4,
            Group::GROUP_1,
            InteractionTestMode::And,
        ));
        f.exclude_collider = self.fixed.get(&id).copied();
        let m = c.move_shape(dt, &self.w.query_pipeline_with_filter(f), &*sh, &pose(at, Quat::IDENTITY), v(mv), |_| {});
        pos + g(m.translation)
    }
    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32, h: Option<&Height>) -> Option<Hit> {
        let d = dir.normalize_or_zero();
        let f = QueryFilter::default().groups(InteractionGroups::new(
            Group::GROUP_4,
            Group::GROUP_1 | Group::GROUP_3,
            InteractionTestMode::And,
        ));
        let mut best =
            self.w.query_pipeline_with_filter(f).cast_ray_and_get_normal(&Ray::new(v(from), v(d)), max, true).map(
                |(c, i)| Hit {
                    entity: self.w.colliders[c].user_data as u32,
                    pos: from + d * i.time_of_impact,
                    normal: g(i.normal),
                    dist: i.time_of_impact,
                },
            );
        // Boden: in Schritten entlanggehen, dann verfeinern
        if let Some(h) = h {
            let lim = best.as_ref().map_or(max, |b| b.dist);
            let (mut a, mut t) = (0.0, 0.0f32);
            while t < lim {
                t = (t + 0.1 + (from + d * t).distance(from) * 0.02).min(lim);
                let p = from + d * t;
                if p.y < h.at(p.x, p.z) {
                    let mut b = t;
                    for _ in 0..12 {
                        let m = (a + b) * 0.5;
                        let p = from + d * m;
                        if p.y < h.at(p.x, p.z) { b = m } else { a = m }
                    }
                    let p = from + d * a;
                    best = Some(Hit { entity: 0, pos: p, normal: h.normal(p.x, p.z), dist: a });
                    break;
                }
                a = t;
            }
        }
        best
    }
}

/// Kürzester Abstand zweier Strecken und der Punkt auf der zweiten.
pub fn seg_seg(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (f32, Vec3) {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1).max(1e-8), d2.dot(d2).max(1e-8), d2.dot(r));
    let (c, b) = (d1.dot(r), d1.dot(d2));
    let den = a * e - b * b;
    let mut s = if den > 1e-8 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let t = ((b * s + f) / e).clamp(0.0, 1.0);
    s = ((b * t - c) / a).clamp(0.0, 1.0);
    let y = p2 + d2 * t;
    ((p1 + d1 * s).distance(y), y)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segments() {
        let (d, p) = seg_seg(Vec3::ZERO, Vec3::X, Vec3::new(0.5, 1.0, -1.0), Vec3::new(0.5, 1.0, 1.0));
        assert!((d - 1.0).abs() < 1e-5 && p.distance(Vec3::new(0.5, 1.0, 0.0)) < 1e-5);
    }
    #[test]
    fn walls_stop_and_slide() {
        let mut p = Phys::default();
        p.fixed(
            1,
            &ColliderDesc { shape: "box".into(), size: vec![0.5, 2.0, 5.0], offset: Vec3::ZERO },
            "",
            Vec3::new(2.0, 0.0, 0.0),
            Quat::IDENTITY,
            Vec3::ONE,
        )
        .unwrap();
        p.step(0.016, |_, _, _| {});
        let mut at = Vec3::ZERO;
        for _ in 0..100 {
            at = p.slide(0, at, 0.3, 1.8, Vec3::new(0.05, 0.0, 0.02), 0.016);
        }
        assert!(at.x < 1.25 && at.z > 1.5, "{at}");
        assert_eq!(p.ray(Vec3::new(0.0, 1.0, 0.0), Vec3::X, 9.0, None).unwrap().entity, 1);
    }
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
    #[test]
    fn terrain_matches_height_map() {
        let n = 65;
        let h = Height { n, min: -32.0, step: 1.0, y: (0..n * n).map(|k| (k / n) as f32 * 0.05).collect() };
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
