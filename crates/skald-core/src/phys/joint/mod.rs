//! Gelenke zwischen losen Körpern, festen Dingen, Knochen und der Welt. Sie haben Motoren und können reißen.
mod apart;
mod chain;
mod setting;
#[cfg(test)]
mod tests;

pub use apart::Apart;
pub use setting::Setting;

use super::{Phys, Tag, g, pose, v};
use crate::scene::JointDesc;
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use std::collections::BTreeMap;

/// Ende eines Gelenks: Ding und Knochen, `id` 0 = die Welt
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct End {
    pub id: u32,
    pub bone: Option<usize>,
}
#[derive(Clone)]
pub struct Link {
    pub name: String,
    pub a: End,
    pub b: End,
    kind: Kind,
    /// Die Enden stoßen nicht aneinander
    apart: bool,
    pub(in crate::phys) joint: ImpulseJointHandle,
    /// Bruchstück, an dem dieses Ende jetzt hängt, für `a` und `b`
    pub(in crate::phys) chip: [Option<ColliderHandle>; 2],
    /// Glied eines Seils, dazu das Gelenk, das dessen Enden zusammenhält, 0 = keines
    rope: Option<u32>,
    /// 0 = reißt nie
    pub strength: f32,
    /// Zug im letzten Schritt, N
    pub force: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Turn,
    Slide,
    Other,
}
#[derive(Clone, Default)]
pub(super) struct Joints {
    pub(in crate::phys) list: BTreeMap<u32, Link>,
    next: u32,
    /// Unbewegter Körper, an dem alles hängt, was an der Welt hängt
    world: Option<RigidBodyHandle>,
    /// Mitgeführte Körper für Dinge und Knochen, die sich nicht von selbst bewegen
    pegs: BTreeMap<End, RigidBodyHandle>,
}
impl Joints {
    /// Gelenke an den Knochen einer Figur, `true`: sie ist das erste Ende
    pub fn ends_of(&self, id: u32) -> Vec<(End, ImpulseJointHandle, bool)> {
        let of = |l: &Link| [(l.b, l.joint, true), (l.a, l.joint, false)];
        self.list.values().flat_map(of).filter(|e| e.0.id == id && e.0.bone.is_some()).collect()
    }
}
/// Motor eines Gelenks: Ziel und Geschwindigkeit in Bogenmaß oder Metern
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    pub target: Option<f32>,
    pub speed: Option<f32>,
    pub stiffness: f32,
    pub damping: f32,
    pub force: f32,
}
const LIN: JointAxesMask = JointAxesMask::LIN_AXES;

impl Phys {
    pub(super) fn end(&mut self, e: End, at: (Vec3, Quat)) -> RigidBodyHandle {
        if e.id == 0 {
            let w = &mut self.w;
            return *self.joints.world.get_or_insert_with(|| w.insert_body(RigidBodyBuilder::fixed()));
        }
        if e.bone.is_none()
            && let Some(h) = self.bodies.get(&e.id)
        {
            return *h;
        }
        if let Some(h) = e.bone.and_then(|b| self.limbs.get(&(e.id, b))) {
            return *h;
        }
        let peg = RigidBodyBuilder::kinematic_position_based().pose(pose(at.0, at.1));
        *self.joints.pegs.entry(e).or_insert_with(|| self.w.insert_body(peg))
    }
    /// Verbinden. `pa` und `pb` sind die Lagen der Enden, `d.at` zählt in den Achsen von `a`.
    pub fn join(&mut self, d: &JointDesc, a: End, pa: (Vec3, Quat), b: End, pb: (Vec3, Quat)) -> u32 {
        let (ha, hb) = (self.end(a, pa), self.end(b, pb));
        let frame = Quat::from_rotation_arc(Vec3::X, d.axis.normalize());
        let spot = pa.0 + pa.1 * d.at;
        let far = d.to.map_or(spot, |t| pb.0 + pb.1 * t);
        let back = pb.1.inverse();
        let kind = match &d.kind[..] {
            "hinge" => Kind::Turn,
            "slider" => Kind::Slide,
            _ => Kind::Other,
        };
        let locked = match &d.kind[..] {
            "hinge" => LIN | JointAxesMask::ANG_Y | JointAxesMask::ANG_Z,
            "slider" => JointAxesMask::ANG_AXES | JointAxesMask::LIN_Y | JointAxesMask::LIN_Z,
            "fixed" => JointAxesMask::all(),
            "spring" | "rope" => JointAxesMask::empty(),
            _ => LIN,
        };
        let mut j = GenericJoint::new(locked);
        j.set_local_frame1(pose(back * (far - pb.0), back * pa.1 * frame));
        j.set_local_frame2(pose(d.at, frame));
        j.set_contacts_enabled(d.contacts);
        // Motoren rechnen in Nm und N, egal wie schwer das ist, was sie bewegen
        for x in [JointAxis::LinX, JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ] {
            j.set_motor_model(x, MotorModel::ForceBased);
        }
        let long = d.length.unwrap_or(spot.distance(far));
        match &d.kind[..] {
            "hinge" => {
                d.limit.map(|l| j.set_limits(JointAxis::AngX, l.map(f32::to_radians)));
            }
            "slider" => {
                d.limit.map(|l| j.set_limits(JointAxis::LinX, l));
            }
            "ball" => {
                d.limit.map(|l| j.set_limits(JointAxis::AngX, l.map(f32::to_radians)));
                for x in [JointAxis::AngY, JointAxis::AngZ] {
                    d.swing.map(|s| j.set_limits(x, [-s.to_radians(), s.to_radians()]));
                }
            }
            "rope" => {
                j.coupled_axes = LIN;
                j.set_limits(JointAxis::LinX, [0.0, long]);
            }
            "spring" => {
                j.coupled_axes = LIN;
                j.set_motor_position(JointAxis::LinX, long, d.stiffness, d.damping);
            }
            _ => {}
        }
        // Reibung bremst jede freie Drehung, bei der Schiene die Bewegung
        if d.friction > 0.0 && d.kind != "spring" {
            let axes: &[JointAxis] = match kind {
                Kind::Turn => &[JointAxis::AngX],
                Kind::Slide => &[JointAxis::LinX],
                Kind::Other => &[JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ],
            };
            for x in axes {
                j.set_motor_velocity(*x, 0.0, 1e3);
                j.set_motor_max_force(*x, d.friction);
            }
        }
        let joint = self.w.insert_impulse_joint(hb, ha, j);
        self.joints.next += 1;
        let id = self.joints.next;
        let (name, apart, strength) = (d.name.clone(), !d.contacts, d.strength);
        if apart {
            self.part(a.id, b.id);
        }
        let link = Link { name, a, b, kind, apart, joint, chip: [None; 2], rope: None, strength, force: 0.0 };
        self.joints.list.insert(id, link);
        if d.target.is_some() || d.speed.is_some() {
            let k = if kind == Kind::Turn { 1f32.to_radians() } else { 1.0 };
            let (target, speed) = (d.target.map(|t| t * k), d.speed.map(|s| s * k));
            self.drive(id, Drive { target, speed, stiffness: d.stiffness, damping: d.damping, force: d.force });
        }
        id
    }
    /// Motor eines Scharniers oder einer Schiene stellen. Ohne Ziel und Geschwindigkeit läuft es frei.
    pub fn drive(&mut self, id: u32, d: Drive) -> bool {
        let Some(l) = self.joints.list.get(&id) else { return false };
        let axis = match l.kind {
            Kind::Turn => JointAxis::AngX,
            Kind::Slide => JointAxis::LinX,
            Kind::Other => return false,
        };
        let Some(j) = self.w.impulse_joints.get_mut(l.joint, true) else { return false };
        let stiff = if d.target.is_some() { d.stiffness } else { 0.0 };
        let on = d.target.is_some() || d.speed.is_some();
        j.data.set_motor(
            axis,
            d.target.unwrap_or(0.0),
            d.speed.unwrap_or(0.0),
            stiff,
            if on { d.damping } else { 0.0 },
        );
        j.data.set_motor_max_force(axis, if d.force > 0.0 { d.force } else { f32::MAX });
        true
    }
    /// Stellung eines Gelenks in Bogenmaß oder Metern und wie schnell sie sich ändert
    pub fn joint_at(&self, id: u32) -> Option<(f32, f32)> {
        let l = self.joints.list.get(&id)?;
        let j = self.w.impulse_joints.get(l.joint)?;
        let (b1, b2) = (self.w.bodies.get(j.body1())?, self.w.bodies.get(j.body2())?);
        let (f1, f2) = (*b1.position() * j.data.local_frame1, *b2.position() * j.data.local_frame2);
        let q = |p: Pose| Quat::from_xyzw(p.rotation.x, p.rotation.y, p.rotation.z, p.rotation.w);
        let axis = q(f1) * Vec3::X;
        Some(match l.kind {
            Kind::Turn => {
                let r = q(f1).inverse() * q(f2);
                let a = 2.0 * r.x.atan2(r.w);
                let a = (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                (a, (g(b2.angvel()) - g(b1.angvel())).dot(axis))
            }
            _ => {
                let (p1, p2) = (g(f1.translation), g(f2.translation));
                let v2 = g(b2.velocity_at_point(v(p2))) - g(b1.velocity_at_point(v(p2)));
                match l.kind {
                    Kind::Slide => ((p2 - p1).dot(axis), v2.dot(axis)),
                    _ => (p1.distance(p2), v2.dot((p2 - p1).normalize_or_zero())),
                }
            }
        })
    }
    /// Misst dieses Gelenk einen Winkel?
    pub fn turns(&self, id: u32) -> bool {
        self.joints.list.get(&id).is_some_and(|l| l.kind == Kind::Turn)
    }
    pub fn set_strength(&mut self, id: u32, n: f32) {
        if let Some(l) = self.joints.list.get_mut(&id) {
            l.strength = n;
        }
    }
    pub fn joint(&self, id: u32) -> Option<&Link> {
        self.joints.list.get(&id)
    }
    /// Enden eines Gelenks in der Welt
    pub fn joint_ends(&self, id: u32) -> Option<[Vec3; 2]> {
        let j = self.w.impulse_joints.get(self.joints.list.get(&id)?.joint)?;
        let at = |h, f: Pose| self.w.bodies.get(h).map(|b| g((*b.position() * f).translation));
        Some([at(j.body2(), j.data.local_frame2)?, at(j.body1(), j.data.local_frame1)?])
    }
    pub fn find_joint(&self, name: &str) -> Option<u32> {
        self.joints.list.iter().find(|(_, l)| l.name == name).map(|(id, _)| *id)
    }
    pub fn unjoin(&mut self, id: u32) {
        let Some(l) = self.joints.list.remove(&id) else { return };
        self.w.remove_impulse_joint(l.joint);
        self.recount();
        self.part_rope(l.rope);
    }
    /// Gelenke, deren Körper es nicht mehr gibt, vergessen
    pub(super) fn sweep_joints(&mut self) {
        let j = &self.w.impulse_joints;
        let mut gone = vec![];
        self.joints.list.retain(|_, l| {
            let here = j.contains(l.joint);
            if !here {
                gone.push(l.rope);
            }
            here
        });
        if !gone.is_empty() {
            self.recount();
        }
        gone.into_iter().for_each(|r| self.part_rope(r));
        if !self.joints.pegs.is_empty() {
            let used: std::collections::BTreeSet<End> = self.joints.list.values().flat_map(|l| [l.a, l.b]).collect();
            self.drop_pegs(|e| !used.contains(e));
        }
    }
    /// Mitgeführte Enden, die es nicht mehr gibt. Was an ihnen hing, fällt
    pub fn drop_pegs(&mut self, gone: impl Fn(&End) -> bool) {
        let ends: Vec<End> = self.joints.pegs.keys().filter(|e| gone(e)).copied().collect();
        for h in ends.iter().filter_map(|e| self.joints.pegs.remove(e)).collect::<Vec<_>>() {
            self.w.remove_body(h);
        }
    }
    /// Mitgeführte Enden dorthin ziehen, wo ihr Ding jetzt ist. `at` kennt Dinge und Knochen. Was so weit springt wie
    /// `leap` Meter, zieht um, statt mit diesem Schwung an allem zu reißen, was daran hängt
    pub fn pull_pegs(&mut self, leap: f32, at: impl Fn(End) -> Option<(Vec3, Quat)>) {
        for (e, h) in &self.joints.pegs {
            let (Some((p, q)), Some(b)) = (at(*e), self.w.bodies.get_mut(*h)) else { continue };
            if g(b.translation()).distance(p) >= leap {
                b.set_position(pose(p, q), true);
            } else {
                b.set_next_kinematic_position(pose(p, q));
            }
        }
    }
    /// Kräfte ablesen und reißen lassen, was zu stark gezogen wird. Gibt Nummer, Name und Ort zurück.
    pub fn strain(&mut self) -> Vec<(u32, String, Vec3)> {
        let p = &self.w.integration_parameters;
        let sub = p.dt / p.num_solver_iterations.max(1) as f32;
        let mut torn = vec![];
        for (id, l) in &mut self.joints.list {
            let Some(j) = self.w.impulse_joints.get(l.joint) else { continue };
            l.force = Vec3::new(j.impulses[0], j.impulses[1], j.impulses[2]).length() / sub;
            if l.strength > 0.0 && l.force > l.strength {
                torn.push((*id, l.name.clone()));
            }
        }
        let torn: Vec<_> =
            torn.into_iter().map(|(id, n)| (id, n, self.joint_ends(id).map_or(Vec3::ZERO, |e| e[1]))).collect();
        torn.iter().for_each(|t| self.unjoin(t.0));
        torn
    }
}
