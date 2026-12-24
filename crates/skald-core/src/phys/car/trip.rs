//! Ein Auto, das allein ein Stück weit fährt: für jede Eingabe eines Mitspielers einmal, beim Server und bei ihm selbst.
//! Damit beide auf dasselbe kommen, zählen nur feste Dinge, und nichts bleibt vom letzten Mal übrig. Alles, was sich
//! bewegt, trifft es danach im gemeinsamen Schritt.
use super::{super::many, *};
use crate::world::is_plant;
use rapier3d::parry::{bounding_volume::Aabb, query::ShapeCastOptions, shape::Shape};

/// So weit um das Auto zählt etwas, in Metern
const ROOM: f32 = 0.3;
/// Näher kommt nichts, ohne es zu berühren
const NEAR: f32 = 0.03;

/// Der Weg eines Autos in `dt` Sekunden und sein Tempo danach
#[derive(Clone, Copy, Debug)]
pub struct Trip {
    pub from: (Vec3, Quat),
    pub to: (Vec3, Quat),
    pub vel: Vec3,
    pub spin: Vec3,
    pub dt: f32,
}
/// Wie es wirklich ausging
#[derive(Clone, Debug)]
pub struct Stopped {
    pub to: (Vec3, Quat),
    pub vel: Vec3,
    pub spin: Vec3,
    pub hits: Vec<Crash>,
}

impl Phys {
    /// Ein Auto stößt niemanden an und niemand stößt es an, solange `on` gilt
    pub fn car_alone(&mut self, id: u32, on: bool) {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return };
        for c in b.colliders().to_vec() {
            if let Some(c) = self.w.colliders.get_mut(c) {
                c.set_collision_groups(if on { group(Group::NONE, Group::NONE) } else { car_group() });
            }
        }
    }
    /// Ein Auto fährt durch andere Autos hindurch, solange `on` gilt. An alles andere stößt es weiter
    pub fn car_through(&mut self, id: u32, on: bool) {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return };
        let g = if on { group(CAR, (Group::ALL ^ SOIL) ^ CAR) } else { car_group() };
        for c in b.colliders().to_vec() {
            if let Some(c) = self.w.colliders.get_mut(c) {
                c.set_collision_groups(g);
            }
        }
    }
    /// Stößt es auf diesem Weg an etwas Festes? Dann: wo und wie es danach dasteht
    pub fn car_trip(&self, id: u32, d: &CarDesc, t: &Trip, soft: &dyn Fn(u32) -> bool) -> Option<Stopped> {
        // Ohne Zeit gibt es kein Tempo, und eine Teilung durch null hielte den ganzen Schritt an
        if t.dt < 1e-5 {
            return None;
        }
        let body = self.w.bodies.get(*self.bodies.get(&id)?)?;
        let shape = self.w.colliders.get(*body.colliders().first()?)?.shared_shape().clone();
        let around = |(p, q): (Vec3, Quat)| shape.compute_aabb(&pose(p, q));
        let (a, b) = (around(t.from), around(t.to));
        let (low, high) = (g(a.mins).min(g(b.mins)), g(a.maxs).max(g(b.maxs)));
        let room = Aabb::new(v(low - Vec3::splat(ROOM)), v(high + Vec3::splat(ROOM)));
        let hard = |_: ColliderHandle, c: &Collider| {
            let who = c.user_data as u32;
            !is_plant(who) && !soft(who)
        };
        let f = QueryFilter::only_fixed().groups(car_group()).exclude_sensors().predicate(&hard);
        let q = self.w.query_pipeline_with_filter(f);
        let mut near: Vec<(ColliderHandle, &Collider)> = q.intersect_aabb_conservative(room).collect();
        if near.is_empty() || !touches(&q, &*shape, t) {
            return None;
        }
        // Beim Mitspieler haben sie andere Nummern und stehen in einer anderen Reihenfolge
        near.sort_by(|a, b| place(a.1).total_cmp(&place(b.1)).then_with(|| a.1.user_data.cmp(&b.1.user_data)));
        let mut w = PhysicsWorld { gravity: V::ZERO, ..Default::default() };
        w.narrow_phase = NarrowPhase::with_query_dispatcher(super::super::ask::Ask);
        w.set_thread_pool(many::alone());
        w.integration_parameters.num_solver_iterations = self.rules.iterations;
        let n = (t.dt * 60.0 / 1.25).ceil().clamp(1.0, 4.0) * self.rules.steps as f32;
        w.integration_parameters.dt = (t.dt / n).max(1e-4);
        for (_, c) in near {
            w.insert_collider(c.clone(), None);
        }
        // Mittleres Tempo über das Stück, damit er ohne Wand genau am Ende ankommt
        let mid = d.middle();
        let way = (t.to.0 + t.to.1 * mid) - (t.from.0 + t.from.1 * mid);
        let (vel, spin) = (way / t.dt, spin_between(t.from.1, t.to.1, t.dt));
        let (body, hull) = kit(d, ColliderBuilder::new(shape), t.from.0, t.from.1);
        let (h, _) = w.insert(body.linvel(v(vel)).angvel(v(spin)), hull);
        let mut hits: Vec<Crash> = vec![];
        for _ in 0..n as u32 {
            w.step();
            for c in crashes(&w, h) {
                match hits.iter_mut().find(|o| o.with == c.with) {
                    Some(o) if o.impulse >= c.impulse => o.impulse += c.impulse,
                    Some(o) => *o = Crash { impulse: o.impulse + c.impulse, ..c },
                    None => hits.push(c),
                }
            }
        }
        let b = w.bodies.get(h)?;
        let (p, r) = (g(b.translation()), b.rotation());
        let (dv, dw) = (g(b.linvel()) - vel, g(b.angvel()) - spin);
        if hits.is_empty() && dv.length_squared() < 1e-6 {
            return None;
        }
        hits.sort_by(|a, b| b.impulse.total_cmp(&a.impulse));
        let to = (p, Quat::from_xyzw(r.x, r.y, r.z, r.w).normalize());
        Some(Stopped { to, vel: t.vel + dv, spin: t.spin + dw, hits })
    }
}
/// Kommt es auf dem geraden Weg an etwas? Meistens nicht: In der Nähe ist fast immer nur die Straße unter ihm, und die
/// ganze Rechnung kostet viel mehr als diese Frage
fn touches(q: &QueryPipeline, shape: &dyn Shape, t: &Trip) -> bool {
    let ball = shape.compute_local_bounding_sphere();
    let turn = t.from.1.angle_between(t.to.1) * (g(ball.center).length() + ball.radius);
    let way = t.to.0 - t.from.0;
    // Ganz ohne Weg fände die Suche auch das nicht, worin es schon steckt
    let way = if way.length_squared() < 1e-6 { Vec3::NEG_Y * 1e-3 } else { way };
    let o = ShapeCastOptions {
        max_time_of_impact: 1.0,
        target_distance: NEAR + turn,
        stop_at_penetration: true,
        compute_impact_geometry_on_penetration: false,
    };
    q.cast_shape(&pose(t.from.0, t.from.1), v(way), shape, o).is_some()
}
fn place(c: &Collider) -> f32 {
    let p = c.translation();
    p.x * 1.37 + p.y * 0.71 + p.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phys::tests::boxed;
    use skald_drive::CarDesc;

    fn trip(x: f32, vel: Vec3) -> Trip {
        let (dt, q) = (1.0 / 60.0, Quat::IDENTITY);
        let from = Vec3::new(x, 0.0, 0.0);
        Trip { from: (from, q), to: (from + vel * dt, q), vel, spin: Vec3::ZERO, dt }
    }
    #[test]
    fn a_wall_stops_a_car_the_same_way_every_time() {
        let (d, _) = CarDesc::preset("gt").unwrap();
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(5.0, 1.0, 0.0), Vec3::new(0.5, 3.0, 50.0));
        p.car(2, &d, Vec3::ZERO, Quat::IDENTITY).unwrap();
        p.step(0.016, |_, _, _| {});
        let none = |_: u32| false;
        // Weit weg geschieht nichts
        assert!(p.car_trip(2, &d, &trip(0.0, Vec3::X * 10.0), &none).is_none());
        let (mut x, mut vel) = (0.0, Vec3::new(10.0, 0.0, -20.0));
        let mut struck = false;
        for _ in 0..60 {
            let t = trip(x, vel);
            let (a, b) = (p.car_trip(2, &d, &t, &none), p.car_trip(2, &d, &t, &none));
            match (a, b) {
                (Some(a), Some(b)) => {
                    assert!(a.to == b.to && a.vel == b.vel);
                    assert!(a.hits.iter().all(|h| h.with == 1));
                    struck |= !a.hits.is_empty();
                    (x, vel) = (a.to.0.x, a.vel.with_y(0.0));
                }
                (None, None) => x = t.to.0.x,
                _ => panic!("the same trip ended in two ways"),
            }
        }
        assert!(struck && x + d.size[1] * 0.5 < 4.6 && vel.x < 1.0 && vel.z < -10.0, "{x} {vel}");
        // Eine Kiste, die beim Server nachgibt, hält hier niemanden auf
        assert!(p.car_trip(2, &d, &trip(3.4, Vec3::X * 10.0), &|w| w == 1).is_none());
    }
}
