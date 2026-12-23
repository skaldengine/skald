//! Zusammenstöße: wo, wie schnell und wie heftig zwei Körper aufeinandertreffen.
use super::{Phys, Tag, g, layer};
use glam::Vec3;
use rapier3d::prelude::*;
use std::sync::Mutex;

/// Langsamer ist kein Aufprall, sondern Liegen und Rollen
const SLOW: f32 = 0.35;

/// Ein Aufprall
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: Tag,
    pub b: Tag,
    pub pos: Vec3,
    /// Von `a` nach `b`
    pub normal: Vec3,
    /// Geschwindigkeit aufeinander zu, m/s
    pub speed: f32,
    /// Ns
    pub impulse: f32,
}
impl Contact {
    /// Dieselbe Berührung aus der Sicht von `b`
    pub fn flip(self) -> Self {
        Self { a: self.b, b: self.a, normal: -self.normal, ..self }
    }
}
#[derive(Default)]
pub(super) struct Ear(Mutex<Vec<Contact>>);

impl EventHandler for Ear {
    fn handle_collision_event(
        &self,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        e: CollisionEvent,
        pair: Option<&ContactPair>,
    ) {
        let (CollisionEvent::Started(a, b, _), Some(pair)) = (e, pair) else { return };
        let (Some(ca), Some(cb)) = (colliders.get(a), colliders.get(b)) else { return };
        let Some((m, k)) = pair.find_deepest_contact() else { return };
        let pos = g(*ca.position() * m.subshape_pos1().map_or(k.local_p1, |s| *s * k.local_p1));
        let normal = g(m.data.normal);
        let body = |c: &Collider| c.parent().and_then(|h| bodies.get(h));
        let vel = |c: &Collider| body(c).map_or(Vec3::ZERO, |b| g(b.velocity_at_point(super::v(pos))));
        // Masse, wie sie der Stoßpunkt spürt: 0 = unbeweglich
        let light = |c: &Collider| {
            body(c).filter(|b| b.is_dynamic()).map_or(0.0, |b| {
                let r = pos - g(b.center_of_mass());
                let i = b.mass_properties().effective_world_inv_inertia;
                1.0 / b.mass().max(1e-4) + g(i * super::v(r.cross(normal))).cross(r).dot(normal).max(0.0)
            })
        };
        let speed = (vel(ca) - vel(cb)).dot(normal);
        let inv = light(ca) + light(cb);
        if speed < SLOW || inv <= 0.0 {
            return;
        }
        let t =
            Contact { a: Tag::of(ca.user_data), b: Tag::of(cb.user_data), pos, normal, speed, impulse: speed / inv };
        self.0.lock().unwrap().push(t);
    }
    fn handle_contact_force_event(&self, _: Real, _: &RigidBodySet, _: &ColliderSet, _: &ContactPair, _: Real) {}
    fn handle_soft_body_tear_event(&self, _: &SoftBodySet, _: &SoftBodyTearEvent) {}
}
impl Ear {
    pub fn take(&mut self) -> Vec<Contact> {
        std::mem::take(self.0.get_mut().unwrap())
    }
}
impl Phys {
    /// Aufpralle des letzten Bildes, die heftigsten zuerst
    pub fn touches(&self) -> &[Contact] {
        &self.heard
    }
    pub(super) fn hear(&mut self) {
        self.heard = self.ear.take();
        self.heard.retain(|t| t.a.id != t.b.id || t.a.id == 0 || t.a.kind != layer::FLESH);
        // Wer zuerst meldet, hängt von den Threads ab, die Reihenfolge danach nicht mehr
        let key = |t: &Contact| (t.a.id, t.a.part, t.b.id, t.b.part);
        self.heard.sort_by(|x, y| y.impulse.total_cmp(&x.impulse).then_with(|| key(x).cmp(&key(y))));
    }
}
