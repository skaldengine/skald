//! Lose Körper und Gelenke, gerechnet von rapier2d. Läufer sind für sie Wände, die sich bewegen. Was fest ist, liegt
//! zusätzlich in [`Solids`](crate::solid::Solids), dort rechnen die Läufer selbst.
mod keep;
mod link;
mod press;
mod rest;

pub use keep::KeptSpace;

use crate::{
    BodyDesc, BodyShape,
    solid::{Form, Solid},
};
use glam::Vec2;
use link::Link;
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

/// Form eines Körpers um seine Mitte
fn outline(d: &BodyDesc, half: Vec2, mid: Vec2, loose: bool, id: u32) -> ColliderBuilder {
    // Auch was ein Skript gerade auf nichts zusammenschrumpft, braucht eine Masse
    let half = half.max(Vec2::splat(0.005));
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
    if d.mass > 0.0 { shape.mass(d.mass) } else { shape.density(1.0) }
}
/// Ein Körper in der Welt
#[derive(Clone)]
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
    /// Wie viele davon lose sind. Ohne sie wird nichts gerechnet
    loose: usize,
    ground: Vec<ColliderHandle>,
    joints: Vec<Link>,
}
impl Space {
    pub fn new(gravity: f32) -> Self {
        let mut s = Self::default();
        s.w.gravity = V::new(0.0, -gravity);
        s
    }
    /// Ändert sie sich, erwacht, was schon lag
    pub fn set_gravity(&mut self, g: f32) {
        let new = V::new(0.0, -g);
        if self.w.gravity == new {
            return;
        }
        self.w.gravity = new;
        for o in self.all.values().filter(|o| o.loose) {
            if let Some(b) = self.w.bodies.get_mut(o.body) {
                b.wake_up(true);
            }
        }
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
                _ => match ColliderBuilder::convex_hull(&s.corners().into_iter().map(v).collect::<Vec<_>>()) {
                    Some(b) => b,
                    None => continue,
                },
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
        let (body, _) = self.w.insert(body, outline(d, half, mid, loose, id));
        self.all.insert(id, One { body, loose, half, mid });
        self.loose += loose as usize;
    }
    /// Schwere und Größe nachziehen, die ein Skript geändert hat
    pub fn refit(&mut self, id: u32, d: &BodyDesc, scale: Vec2) {
        let Some(o) = self.all.get_mut(&id) else { return };
        let heavy = self.w.bodies.get(o.body).is_some_and(|b| b.gravity_scale() != d.gravity);
        if heavy && let Some(b) = self.w.bodies.get_mut(o.body) {
            b.set_gravity_scale(d.gravity, false);
            // Stark: Wer schon fast schlief, schliefe sonst gleich wieder ein
            b.wake_up(true);
        }
        let new = (d.half(scale), d.mid(scale));
        if (o.half, o.mid) == new {
            return;
        }
        (o.half, o.mid) = new;
        let (body, shape) = (o.body, outline(d, new.0, new.1, o.loose, id));
        for c in self.w.bodies[body].colliders().to_vec() {
            self.w.remove_collider(c);
        }
        self.w.insert_collider(shape, Some(body));
    }
    pub fn remove(&mut self, id: u32) {
        if let Some(o) = self.all.remove(&id) {
            self.cut(id);
            self.w.remove_body(o.body);
            self.loose -= o.loose as usize;
        }
    }
    /// Von selbst fallen lassen, oder nur noch dorthin ziehen, wohin man ihn stellt. Gelenke bleiben
    pub fn set_loose(&mut self, id: u32, loose: bool) {
        let Some(o) = self.all.get_mut(&id).filter(|o| o.loose != loose) else { return };
        let Some(b) = self.w.bodies.get_mut(o.body) else { return };
        let kind = if loose { RigidBodyType::Dynamic } else { RigidBodyType::KinematicPositionBased };
        b.set_body_type(kind, true);
        o.loose = loose;
        self.loose = if loose { self.loose + 1 } else { self.loose - 1 };
    }
    pub fn has(&self, id: u32) -> bool {
        self.all.contains_key(&id)
    }
    pub fn any_loose(&self) -> bool {
        self.loose > 0
    }
    /// Ort und Drehung vorgeben. Lose Körper springen dorthin, andere ziehen bis zum nächsten Schritt um
    pub fn place(&mut self, id: u32, at: Vec2, angle: f32) {
        if let Some(o) = self.all.get(&id)
            && let Some(b) = self.w.bodies.get_mut(o.body)
        {
            if o.loose {
                b.set_position(pose(at, angle), true);
            } else if self.loose == 0 {
                // Bis zum nächsten Schritt kann viel Zeit vergehen, und dann führe es den ganzen Weg auf einmal
                b.set_position(pose(at, angle), false);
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
            if !b.is_enabled() {
                continue;
            }
            f(*id, g(b.translation()), b.rotation().angle());
        }
    }
    /// Lose Körper als Kästen für die Läufer: Sie stehen darauf und stoßen daran
    pub fn boxes(&self, dt: f32) -> impl Iterator<Item = Solid> {
        self.all.iter().filter(|o| o.1.loose && self.w.bodies[o.1.body].is_enabled()).map(move |(id, o)| {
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
    fn other_gravity_wakes_what_lay_still() {
        let mut s = Space::new(30.0);
        s.set_ground(&[Solid::rect(vec(-5.0, -1.0), vec(5.0, 0.0))]);
        s.add(3, &BodyDesc::default(), vec(0.0, 0.0), 0.0, Vec2::ONE, true);
        (0..600).for_each(|_| s.step(DT, |_, _, _| {}));
        s.set_gravity(-10.0);
        let mut at = Vec2::ZERO;
        (0..60).for_each(|_| s.step(DT, |_, p, _| at = p));
        assert!(at.y > 2.0, "{at}");
    }
    #[test]
    fn size_and_gravity_can_change_while_it_lies_there() {
        let (mut s, mut d) = (Space::new(30.0), BodyDesc::default());
        s.set_ground(&[Solid::rect(vec(-5.0, -1.0), vec(5.0, 0.0))]);
        s.add(3, &d, vec(0.0, 0.0), 0.0, Vec2::ONE, true);
        (0..60).for_each(|_| s.step(DT, |_, _, _| {}));
        d.size = [1.0, 2.0];
        s.refit(3, &d, Vec2::ONE);
        (0..60).for_each(|_| s.step(DT, |_, _, _| {}));
        assert!((s.boxes(DT).next().unwrap().max.y - 2.0).abs() < 0.03);
        assert!(s.ray(vec(-4.0, 1.7), vec(8.0, 0.0), 0).is_some());
        d.gravity = -1.0;
        s.refit(3, &d, Vec2::ONE);
        let mut at = Vec2::ZERO;
        (0..30).for_each(|_| s.step(DT, |_, p, _| at = p));
        assert!(at.y > 1.0, "{at}");
    }
    #[test]
    fn a_wall_that_moved_while_nothing_was_loose_does_not_sweep() {
        let mut s = Space::new(0.0);
        s.add(1, &BodyDesc::default(), vec(-20.0, 0.0), 0.0, Vec2::ONE, false);
        s.place(1, vec(20.0, 0.0), 0.0);
        s.add(2, &BodyDesc::default(), vec(-20.0, 0.0), 0.0, Vec2::ONE, true);
        let mut at = Vec2::ZERO;
        (0..30).for_each(|_| s.step(DT, |_, p, _| at = p));
        assert!((at - vec(-20.0, 0.0)).length() < 0.01, "{at}");
    }
}
