//! Glieder schlaffer Figuren als Körper: aufstellen, verbinden, von Muskeln bewegen lassen.
use super::{End, Phys, Tag, g, layer::*, pose, v};
use crate::anim::{Form, Socket};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

/// Neues Glied
pub struct LimbDesc<'a> {
    pub id: u32,
    pub bone: usize,
    pub part: u32,
    pub form: &'a Form,
    pub at: (Vec3, Quat),
    pub scale: f32,
    pub mass: f32,
    pub vel: Vec3,
    pub spin: Vec3,
    pub kind: u16,
    /// Folgt der Animation, statt zu fallen
    pub led: bool,
}
/// Bewegung eines Gliedes
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub at: (Vec3, Quat),
    pub vel: Vec3,
    pub spin: Vec3,
    pub asleep: bool,
}
pub type LimbId = RigidBodyHandle;
pub type TieId = ImpulseJointHandle;

impl Phys {
    pub fn add_limb(&mut self, d: &LimbDesc) -> LimbId {
        let s = d.scale;
        let shape = match *d.form {
            Form::Capsule { a, b, r } => ColliderBuilder::capsule_from_endpoints(v(a * s), v(b * s), r * s),
            Form::Box { mid, half } => {
                // Runde Kanten gleiten über Stufen, statt an ihnen hängen zu bleiben
                let r = half.min_element() * 0.35 * s;
                let h = half * s - r;
                ColliderBuilder::round_cuboid(h.x, h.y, h.z, r).translation(v(mid * s))
            }
        };
        let shape = shape
            .mass(d.mass)
            .friction(0.65)
            .restitution(0.02)
            .user_data(Tag::new(d.id, d.part, d.kind).pack())
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .collision_groups(group(LIMB, Group::ALL ^ MAN));
        let body = if d.led { RigidBodyBuilder::kinematic_position_based() } else { RigidBodyBuilder::dynamic() }
            .pose(pose(d.at.0, d.at.1))
            .linvel(v(d.vel))
            .angvel(v(d.spin))
            .linear_damping(0.05)
            .angular_damping(0.6)
            .additional_solver_iterations(4)
            .user_data(d.id as u128);
        let (h, _) = self.w.insert(body, shape);
        self.limbs.insert((d.id, d.bone), h);
        self.others += 1;
        h
    }
    /// Zwei Glieder verbinden
    pub fn tie_limb(&mut self, parent: LimbId, child: LimbId, s: &Socket, scale: f32) -> TieId {
        let mut j = GenericJoint::new(JointAxesMask::LIN_AXES);
        j.set_local_frame1(pose(s.on * scale, s.parent));
        j.set_local_frame2(pose(s.at * scale, s.child));
        for (x, l) in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ].into_iter().zip(s.limit) {
            j.set_limits(x, l);
        }
        j.set_contacts_enabled(false);
        self.w.insert_impulse_joint(parent, child, j)
    }
    /// Muskeln eines Gelenks: Drehung des Kindes gegen das Elternteil in dessen Achsen, höchstens `torque` Nm
    pub fn flex(&mut self, j: TieId, s: &Socket, turn: Vec3, torque: f32) {
        let Some(j) = self.w.impulse_joints.get_mut(j, false) else { return };
        let w = s.parent.inverse() * turn;
        for (x, w) in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ].into_iter().zip(w.to_array()) {
            j.data.set_motor_velocity(x, w, 3000.0);
            j.data.set_motor_max_force(x, torque);
        }
    }
    pub fn limb(&self, h: LimbId) -> Option<Motion> {
        let b = self.w.bodies.get(h)?;
        let r = b.rotation();
        Some(Motion {
            at: (g(b.translation()), Quat::from_xyzw(r.x, r.y, r.z, r.w)),
            vel: g(b.linvel()),
            spin: g(b.angvel()),
            asleep: b.is_sleeping(),
        })
    }
    /// Geführtes Glied zur Haltung der Animation ziehen
    pub fn lead(&mut self, h: LimbId, at: (Vec3, Quat)) {
        if let Some(b) = self.w.bodies.get_mut(h) {
            b.set_next_kinematic_position(pose(at.0, at.1));
        }
    }
    /// Glied loslassen oder wieder führen
    pub fn let_go(&mut self, h: LimbId, free: bool) {
        if let Some(b) = self.w.bodies.get_mut(h) {
            let t = if free { RigidBodyType::Dynamic } else { RigidBodyType::KinematicPositionBased };
            b.set_body_type(t, true);
        }
    }
    /// Stoß in Ns an einem Punkt eines Gliedes, höchstens `most` m/s
    pub fn hit_limb(&mut self, h: LimbId, j: Vec3, at: Vec3, most: f32) {
        if let Some(b) = self.w.bodies.get_mut(h) {
            b.apply_impulse_at_point(v(j.clamp_length_max(b.mass() * most)), v(at), true);
        }
    }
    pub fn throw_limb(&mut self, h: LimbId, dv: Vec3, spin: Vec3) {
        if let Some(b) = self.w.bodies.get_mut(h) {
            let (l, a) = (g(b.linvel()) + dv, g(b.angvel()) + spin);
            b.set_linvel(v(l), true);
            b.set_angvel(v(a), true);
        }
    }
    /// Alle Glieder einer Figur entfernen. Was an ihnen hing, hängt wieder an den Knochen der Animation.
    pub fn drop_limbs(&mut self, id: u32) {
        let mine: Vec<_> = self.limbs.range((id, 0)..=(id, usize::MAX)).map(|(k, h)| (*k, *h)).collect();
        for (k, _) in &mine {
            self.limbs.remove(k);
        }
        self.rebind(id);
        for (_, h) in &mine {
            self.w.remove_body(*h);
        }
        self.others -= mine.len();
    }
    /// Gelenke an Knochen dieser Figur an ihre Glieder umhängen, oder zurück, wenn es keine mehr gibt
    pub fn rebind(&mut self, id: u32) {
        let hang: Vec<(End, ImpulseJointHandle, bool)> = self.joints.ends_of(id);
        for (e, j, first) in hang {
            let Some(old) = self.w.impulse_joints.get(j) else { continue };
            let (b1, b2) = (old.body1(), old.body2());
            let at = self.w.bodies.get(if first { b1 } else { b2 }).map(|b| *b.position()).unwrap_or_default();
            let r = at.rotation;
            let new = self.end(e, (g(at.translation), Quat::from_xyzw(r.x, r.y, r.z, r.w)));
            let (b1, b2) = if first { (new, b2) } else { (b1, new) };
            self.w.impulse_joints.set_bodies(j, b1, b2, true);
        }
    }
}
