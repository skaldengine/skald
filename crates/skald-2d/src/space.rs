//! Lose Körper und Gelenke, gerechnet von rapier2d. Läufer sind für sie Wände, die sich bewegen. Was fest ist, liegt
//! zusätzlich in [`Solids`](crate::solid::Solids), dort rechnen die Läufer selbst.
use crate::{
    BodyDesc, BodyShape, JointDesc, JointKind,
    solid::{Form, Solid},
};
use anyhow::{Result, ensure};
use glam::Vec2;
use rapier2d::prelude::*;
use std::collections::BTreeMap;

type V = rapier2d::math::Vector;
fn v(a: Vec2) -> V {
    V::new(a.x, a.y)
}
fn g(a: V) -> Vec2 {
    Vec2::new(a.x, a.y)
}
fn pose(p: Vec2, angle: f32) -> Pose {
    Pose::from_parts(v(p), rapier2d::math::Rotation::from_angle(angle))
}

/// Ein Körper in der Welt
struct One {
    body: RigidBodyHandle,
    loose: bool,
    /// Halbe Größe für den, der daraufsteht
    half: Vec2,
    mid: Vec2,
}
#[derive(Default)]
pub struct Space {
    w: PhysicsWorld,
    all: BTreeMap<u32, One>,
    ground: Vec<ColliderHandle>,
    joints: Vec<(JointDesc, ImpulseJointHandle, [u32; 2])>,
}
impl Space {
    pub fn new(gravity: f32) -> Self {
        let mut s = Self::default();
        s.w.gravity = V::new(0.0, -gravity);
        s
    }
    pub fn set_gravity(&mut self, g: f32) {
        self.w.gravity = V::new(0.0, -g);
    }
    /// Feste Flächen der Karten austauschen
    pub fn set_ground(&mut self, all: &[Solid]) {
        for h in std::mem::take(&mut self.ground) {
            self.w.remove_collider(h);
        }
        for s in all {
            let shape = match s.form {
                Form::Box => {
                    let h = (s.max - s.min) * 0.5;
                    ColliderBuilder::cuboid(h.x, h.y).translation(v(s.min + h))
                }
                Form::Slope(l, r) => {
                    let a = s.min;
                    let p = [a, Vec2::new(s.max.x, a.y), Vec2::new(s.max.x, a.y + r), Vec2::new(a.x, a.y + l)];
                    match ColliderBuilder::convex_hull(&p.map(v)) {
                        Some(b) => b,
                        None => continue,
                    }
                }
            };
            self.ground.push(self.w.insert_collider(shape.friction(0.8), None));
        }
    }
    pub fn add(&mut self, id: u32, d: &BodyDesc, at: Vec2, angle: f32, scale: Vec2, loose: bool) {
        self.remove(id);
        let (half, mid) = (d.half(scale), d.mid(scale));
        let body = if loose { RigidBodyBuilder::dynamic() } else { RigidBodyBuilder::kinematic_position_based() };
        let body = body
            .pose(pose(at, angle))
            .linear_damping(d.drag)
            .angular_damping(d.drag * 2.0)
            .gravity_scale(d.gravity)
            .ccd_enabled(loose)
            .user_data(id as u128);
        let body = if d.spin { body } else { body.lock_rotations() };
        let shape = match d.shape {
            // Leicht gerundete Ecken bleiben an den Fugen zwischen zwei Kästen nicht hängen
            BodyShape::Box if loose => {
                let r = (half.min_element() * 0.1).min(0.03);
                ColliderBuilder::round_cuboid(half.x - r, half.y - r, r)
            }
            BodyShape::Box => ColliderBuilder::cuboid(half.x, half.y),
            BodyShape::Circle => ColliderBuilder::ball(half.x),
        };
        let shape = shape.translation(v(mid)).restitution(d.bounce).friction(d.friction).user_data(id as u128);
        let shape = if d.mass > 0.0 { shape.mass(d.mass) } else { shape.density(1.0) };
        let (body, _) = self.w.insert(body, shape);
        self.all.insert(id, One { body, loose, half, mid });
    }
    pub fn remove(&mut self, id: u32) {
        if let Some(o) = self.all.remove(&id) {
            self.w.remove_body(o.body);
            self.joints.retain(|j| !j.2.contains(&id));
        }
    }
    pub fn has(&self, id: u32) -> bool {
        self.all.contains_key(&id)
    }
    pub fn any_loose(&self) -> bool {
        self.all.values().any(|o| o.loose)
    }
    /// Ort und Drehung vorgeben. Lose Körper springen dorthin, andere ziehen bis zum nächsten Schritt um
    pub fn place(&mut self, id: u32, at: Vec2, angle: f32) {
        if let Some(o) = self.all.get(&id)
            && let Some(b) = self.w.bodies.get_mut(o.body)
        {
            if o.loose {
                b.set_position(pose(at, angle), true);
            } else {
                b.set_next_kinematic_position(pose(at, angle));
            }
        }
    }
    pub fn vel(&self, id: u32) -> Vec2 {
        self.all.get(&id).and_then(|o| self.w.bodies.get(o.body)).map_or(Vec2::ZERO, |b| g(b.linvel()))
    }
    pub fn set_vel(&mut self, id: u32, vel: Vec2) {
        if let Some(b) = self.all.get(&id).and_then(|o| self.w.bodies.get_mut(o.body)) {
            b.set_linvel(v(vel), true);
        }
    }
    /// Anstoßen: Geschwindigkeit dazu, dazu Drehung in Bogenmaß je Sekunde
    pub fn push(&mut self, id: u32, vel: Vec2, spin: f32) {
        if let Some(b) = self.all.get(&id).and_then(|o| self.w.bodies.get_mut(o.body)) {
            let (l, a) = (g(b.linvel()) + vel, b.angvel() + spin);
            b.set_linvel(v(l), true);
            b.set_angvel(a, true);
        }
    }
    /// Ein Schritt. `f` bekommt die neue Lage jedes losen Körpers
    pub fn step(&mut self, dt: f32, mut f: impl FnMut(u32, Vec2, f32)) {
        if !self.any_loose() {
            return;
        }
        self.w.integration_parameters.dt = dt.max(1e-4);
        self.w.step();
        for (id, o) in self.all.iter().filter(|o| o.1.loose) {
            let b = &self.w.bodies[o.body];
            f(*id, g(b.translation()), b.rotation().angle());
        }
    }
    /// Lose Körper als Kästen für die Läufer: Sie stehen darauf und stoßen daran
    pub fn boxes(&self, dt: f32) -> impl Iterator<Item = Solid> {
        self.all.iter().filter(|o| o.1.loose).map(move |(id, o)| {
            let b = &self.w.bodies[o.body];
            let r = Vec2::from_angle(b.rotation().angle());
            let at = g(b.translation()) + r.rotate(o.mid);
            let (c, s) = (r.x.abs(), r.y.abs());
            let h = Vec2::new(c * o.half.x + s * o.half.y, s * o.half.x + c * o.half.y);
            Solid { owner: *id, drift: g(b.linvel()) * dt, ..Solid::rect(at - h, at + h) }
        })
    }
    /// Nächster loser Körper auf dem Weg: Anteil, Richtung der Fläche, Nummer
    pub fn ray(&self, from: Vec2, by: Vec2, but: u32) -> Option<(f32, Vec2, u32)> {
        let long = by.length();
        if long < 1e-6 || !self.any_loose() {
            return None;
        }
        let own = |_: ColliderHandle, c: &Collider| c.user_data != 0 && c.user_data != but as u128;
        let filter = QueryFilter::only_dynamic().predicate(&own);
        let (h, hit) = self.w.cast_ray_and_get_normal(&Ray::new(v(from), v(by / long)), long, true, filter)?;
        Some((hit.time_of_impact / long, g(hit.normal), self.w.colliders[h].user_data as u32))
    }

    /// `ids`: die beiden Dinge, das zweite 0 für eine Stelle der Welt
    pub fn join(&mut self, d: &JointDesc, ids: [u32; 2]) -> Result<()> {
        let a = self.all.get(&ids[0]);
        ensure!(a.is_some_and(|a| a.loose), "joint: '{}' is not a loose body", d.a);
        let a = a.unwrap().body;
        let b = match ids[1] {
            0 => self.w.insert_body(RigidBodyBuilder::fixed().translation(v(d.at.unwrap_or_default().into()))),
            id => {
                ensure!(self.all.contains_key(&id), "joint: '{}' has no body", d.b);
                self.all[&id].body
            }
        };
        let (pa, pb) = (self.w.bodies[a].position().to_owned(), self.w.bodies[b].position().to_owned());
        let (la, lb) = (v(d.at_a.into()), v(d.at_b.into()));
        let far = (g(pa.transform_point(la)) - g(pb.transform_point(lb))).length();
        let long = d.length.unwrap_or(far).max(0.01);
        let j: GenericJoint = match d.kind {
            JointKind::Hinge => {
                let mut j = RevoluteJointBuilder::new().local_anchor1(lb).local_anchor2(la);
                if let Some(l) = d.limits {
                    j = j.limits(l.map(f32::to_radians));
                }
                if d.motor != 0.0 {
                    j = j.motor_velocity(d.motor.to_radians(), 1.0).motor_max_force(d.force);
                }
                j.build().into()
            }
            JointKind::Rope => RopeJointBuilder::new(long).local_anchor1(lb).local_anchor2(la).build().into(),
            JointKind::Spring => {
                let j = SpringJointBuilder::new(long, d.stiffness, d.damping);
                j.local_anchor1(lb).local_anchor2(la).build().into()
            }
            JointKind::Weld => {
                let turn = pb.rotation.inverse() * pa.rotation;
                let to = Pose::from_parts(lb, turn);
                FixedJointBuilder::new().local_frame1(to).local_anchor2(la).build().into()
            }
            JointKind::Slide => {
                let mut j = PrismaticJointBuilder::new(v(Vec2::from(d.axis).normalize()));
                j = j.local_anchor1(lb).local_anchor2(la);
                if let Some(l) = d.limits {
                    j = j.limits(l);
                }
                if d.motor != 0.0 {
                    j = j.motor_velocity(d.motor, 1.0).motor_max_force(d.force);
                }
                j.build().into()
            }
        };
        let h = self.w.insert_impulse_joint(b, a, j);
        self.joints.push((d.clone(), h, ids));
        Ok(())
    }
    /// Gelenke dieses Dings lösen
    pub fn cut(&mut self, id: u32) {
        let gone: Vec<_> = self.joints.iter().filter(|j| j.2.contains(&id)).map(|j| j.1).collect();
        for h in gone {
            self.w.remove_impulse_joint(h);
        }
        self.joints.retain(|j| !j.2.contains(&id));
    }
    /// So viele Gelenke halten gerade
    pub fn joined(&self) -> usize {
        self.joints.len()
    }
    /// Alle Gelenke lösen
    pub fn part(&mut self) {
        for j in std::mem::take(&mut self.joints) {
            self.w.remove_impulse_joint(j.1);
        }
    }
    /// Enden aller Gelenke mit einem Bild
    pub fn lines(&self) -> impl Iterator<Item = (&JointDesc, Vec2, Vec2)> {
        self.joints.iter().filter(|j| !j.0.sprite.is_empty()).filter_map(|(d, h, _)| {
            let j = self.w.impulse_joints.get(*h)?;
            let end = |b, at: [f32; 2]| Some(g(self.w.bodies.get(b)?.position().transform_point(v(at.into()))));
            Some((d, end(j.body1(), d.at_b)?, end(j.body2(), d.at_a)?))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn vec(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }
    #[test]
    fn a_crate_falls_and_rests_on_the_ground() {
        let mut s = Space::new(30.0);
        s.set_ground(&[Solid::rect(vec(-5.0, -1.0), vec(5.0, 0.0))]);
        s.add(3, &BodyDesc::default(), vec(0.0, 3.0), 0.0, Vec2::ONE, true);
        let mut at = Vec2::ZERO;
        (0..180).for_each(|_| s.step(DT, |_, p, _| at = p));
        assert!(at.y.abs() < 0.01 && at.x.abs() < 0.01, "{at}");
        let b: Vec<_> = s.boxes(DT).collect();
        assert!((b[0].max.y - 1.0).abs() < 0.02);
        assert_eq!(s.ray(vec(-4.0, 0.5), vec(8.0, 0.0), 0).unwrap().2, 3);
    }
    #[test]
    fn a_rope_holds() {
        let mut s = Space::new(30.0);
        s.add(1, &BodyDesc { size: [0.4, 0.4], ..Default::default() }, vec(1.0, 0.0), 0.0, Vec2::ONE, true);
        let d = JointDesc { kind: JointKind::Rope, a: "a".into(), at: Some([0.0, 0.0]), ..Default::default() };
        s.join(&d, [1, 0]).unwrap();
        let mut far = 0.0f32;
        (0..200).for_each(|_| s.step(DT, |_, p, _| far = far.max(p.length())));
        assert!(far < 1.1, "{far}");
        assert!(s.join(&d, [9, 0]).is_err());
    }
}
