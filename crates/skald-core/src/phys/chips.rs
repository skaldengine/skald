use super::{Moved, Phys, Tag, g, layer::*, pose, v};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use rayon::prelude::*;
use skald_asset::shatter::{Shard, Shards};

const SHRINK: f32 = 0.965;
pub const RUB: f32 = 0.75;
const TINY: f32 = 0.35;

pub struct Shells(Vec<(SharedShape, MassProperties)>);
impl Shells {
    pub fn new(s: &Shards) -> Self {
        let one = |p: &Shard| {
            let points: Vec<_> = p.hull.iter().map(|h| v(*h * SHRINK)).collect();
            let far = p.hull.iter().fold(Vec3::splat(0.004), |a, h| a.max(h.abs())) * 0.8;
            let s = SharedShape::convex_hull(&points).unwrap_or_else(|| SharedShape::cuboid(far.x, far.y, far.z));
            let m = s.mass_properties(1.0);
            (s, m)
        };
        Self(s.pieces.par_iter().map(one).collect())
    }
    fn at(&self, k: u32, scale: Vec3, mass: f32) -> (SharedShape, MassProperties) {
        let (s, m) = &self.0[k as usize];
        let (s, mut m) = if scale == Vec3::ONE {
            (s.clone(), *m)
        } else {
            let s = scaled(s, scale);
            let m = s.mass_properties(1.0);
            (s, m)
        };
        m.set_mass(mass, true);
        (s, m)
    }
}

fn scaled(s: &SharedShape, scale: Vec3) -> SharedShape {
    if let Some(c) = s.as_cuboid() {
        let h = g(c.half_extents) * scale;
        return SharedShape::cuboid(h.x, h.y, h.z);
    }
    let big = s.as_convex_polyhedron().and_then(|c| c.clone().scaled(v(scale)));
    big.map_or_else(|| s.clone(), |c| SharedShape(std::sync::Arc::new(c)))
}

#[derive(Clone, Copy, Debug)]
pub struct Clump {
    pub at: (Vec3, Quat),
    pub vel: Vec3,
    pub mass: f32,
    pub asleep: bool,
}
pub struct NewClump<'a> {
    pub id: u32,
    pub at: (Vec3, Quat),
    pub vel: Vec3,
    pub spin: Vec3,
    pub fixed: bool,
    pub chips: &'a [(u32, Vec3, f32)],
    pub shells: &'a Shells,
    pub scale: Vec3,
    pub kind: u16,
    pub layer: &'a str,
    pub kinds: &'a [u16],
}

fn groups(mass: f32, fixed: bool) -> InteractionGroups {
    match (fixed, mass) {
        (true, _) => group(FIXED, Group::ALL),
        (_, m) if m >= HEFT => group(HEAVY, Group::ALL),
        (_, m) if m < TINY => group(SCRAP, Group::ALL ^ SCRAP),
        _ => group(LIGHT, Group::ALL),
    }
}
fn body(at: (Vec3, Quat), fixed: bool, id: u32) -> RigidBodyBuilder {
    let b = if fixed { RigidBodyBuilder::fixed() } else { RigidBodyBuilder::dynamic() };
    b.pose(pose(at.0, at.1)).linear_damping(0.1).angular_damping(0.5).user_data(id as u128)
}

const SHOT: f32 = 7.0;

impl Phys {
    pub fn add_clump(&mut self, n: &NewClump) -> (RigidBodyHandle, Vec<ColliderHandle>) {
        let b = body(n.at, n.fixed, n.id).linvel(v(n.vel)).angvel(v(n.spin));
        let h = self.w.bodies.insert(b);
        let all: f32 = n.chips.iter().map(|c| c.2).sum();
        let set = groups(all, n.fixed);
        let set = self.rules.groups(n.layer, FIXED).map_or(set, |g| stay(g, set));
        let own = n.chips.iter().map(|(k, mid, mass)| {
            let kind = n.kinds.get(*k as usize).copied().unwrap_or(n.kind);
            let (shape, props) = n.shells.at(*k, n.scale, *mass);
            let c = ColliderBuilder::new(shape);
            c.translation(v(*mid))
                .mass_properties(props)
                .friction(RUB)
                .restitution(0.06)
                .user_data(Tag::new(n.id, k + 1, kind).pack())
                .active_events(ActiveEvents::COLLISION_EVENTS)
                .active_hooks(ActiveHooks::MODIFY_SOLVER_CONTACTS)
                .collision_groups(set)
        });
        let own: Vec<_> = own.collect();
        let c = own.into_iter().map(|c| self.w.colliders.insert_with_parent(c, h, &mut self.w.bodies)).collect();
        self.others += !n.fixed as usize;
        if n.fixed {
            self.stands(n.id, h);
        }
        (h, c)
    }
    pub fn split_clump(&mut self, from: RigidBodyHandle, chips: &[ColliderHandle], id: u32) -> RigidBodyHandle {
        if self.w.bodies[from].is_fixed() {
            self.tell_ruin(id, from, Some(chips));
        }
        let old = &self.w.bodies[from];
        let (r, p) = (old.rotation(), g(old.translation()));
        let at = (p, Quat::from_xyzw(r.x, r.y, r.z, r.w));
        let mass: f32 = chips.iter().filter_map(|c| self.w.colliders.get(*c)).map(|c| c.mass()).sum();
        let (vel, spin, com) = (g(old.linvel()), g(old.angvel()), g(old.center_of_mass()));
        let mids = chips.iter().filter_map(|c| self.w.colliders.get(*c)).map(|c| {
            let at = *c.position() * c.mass_properties().local_com;
            g(at) * c.mass()
        });
        let mid = mids.sum::<Vec3>() / mass.max(1e-6);
        let b = body(at, false, id).linvel(v(vel + spin.cross(mid - com))).angvel(v(spin));
        let h = self.w.bodies.insert(b);
        for c in chips {
            let place = self.w.colliders.get(*c).and_then(|c| c.position_wrt_parent().copied()).unwrap_or_default();
            self.w.colliders.set_parent(*c, Some(h), &mut self.w.bodies);
            if let Some(c) = self.w.colliders.get_mut(*c) {
                c.set_position_wrt_parent(place);
                c.set_collision_groups(stay(c.collision_groups(), groups(mass, false)));
            }
        }
        if let Some(b) = self.w.bodies.get_mut(h) {
            b.recompute_mass_properties_from_colliders(&self.w.colliders);
        }
        self.others += 1;
        self.rehang(h, chips);
        h
    }
    pub fn settle_clump(&mut self, h: RigidBodyHandle) {
        let Some(b) = self.w.bodies.get_mut(h).filter(|b| b.is_dynamic()) else { return };
        let (vel, spin, old) = (g(b.linvel()), g(b.angvel()), g(b.center_of_mass()));
        b.recompute_mass_properties_from_colliders(&self.w.colliders);
        let vel = vel + spin.cross(g(b.center_of_mass()) - old);
        b.set_linvel(v(vel), true);
    }
    pub fn clump(&self, h: RigidBodyHandle) -> Option<Clump> {
        let b = self.w.bodies.get(h)?;
        let r = b.rotation();
        let at = (g(b.translation()), Quat::from_xyzw(r.x, r.y, r.z, r.w));
        Some(Clump { at, vel: g(b.linvel()), mass: b.mass(), asleep: b.is_sleeping() })
    }
    pub fn push_clump(&mut self, h: RigidBodyHandle, j: Vec3, at: Vec3, most: f32) {
        self.free_far(h);
        if let Some(b) = self.w.bodies.get_mut(h).filter(|b| b.is_dynamic()) {
            let r = at - g(b.center_of_mass());
            let j = j.clamp_length_max(b.mass() * most);
            b.apply_impulse(v(j), true);
            let i = b.mass_properties().effective_world_inv_inertia;
            let spin = g(i * v(r.cross(j))).clamp_length_max(9.0);
            b.set_angvel(v(g(b.angvel()) + spin), true);
        }
    }
    pub fn go_on(&mut self, t: Tag, wall: u32, way: Vec3, speed: f32) {
        let h = if t.part == 0 { self.bodies.get(&t.id).copied() } else { None };
        if let Some(b) = h.and_then(|h| self.w.bodies.get_mut(h)) {
            let now = g(b.linvel());
            b.set_linvel(v(now + way * (speed - now.dot(way)).max(0.0)), true);
            if speed > SHOT {
                self.pierce(t.id, wall);
            }
        }
    }
    pub fn slip(&mut self, h: RigidBodyHandle, friction: f32) {
        for c in self.w.bodies.get(h).map(|b| b.colliders().to_vec()).unwrap_or_default() {
            if let Some(c) = self.w.colliders.get_mut(c) {
                c.set_friction(friction);
            }
        }
    }
    pub fn drop_chip(&mut self, c: ColliderHandle) {
        self.w.remove_collider(c);
    }
    pub fn drop_clump(&mut self, h: RigidBodyHandle) {
        self.gone(h);
        if let Some(b) = self.w.bodies.get(h) {
            self.others -= !b.is_fixed() as usize;
            self.w.remove_body(h);
        }
    }
    pub fn roll_clump(&mut self, h: RigidBodyHandle, id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) {
        let Some(b) = self.w.bodies.get(h).filter(|b| b.mass() >= HEFT && !b.is_sleeping()) else { return };
        let all = b.colliders().iter().map(|c| Moved { handle: *c, id, from, to });
        self.rolled.extend(all);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn brick(mid: Vec3, half: Vec3) -> Shard {
        let hull = (0..8).map(|k| half * Vec3::new(sign(k), sign(k >> 1), sign(k >> 2))).collect();
        Shard {
            mid,
            volume: (half * 2.0).element_product(),
            hull,
            low: mid.y - half.y,
            radius: half.length(),
            grade: 0,
        }
    }
    fn sign(k: i32) -> f32 {
        if k & 1 == 0 { -1.0 } else { 1.0 }
    }
    #[test]
    fn stones_that_overlap_come_apart_gently() {
        let (nx, half) = (10, Vec3::new(0.15, 0.1, 0.12));
        let at = |k: usize| {
            let (x, y) = ((k % nx) as f32, k / nx);
            Vec3::new(x * 0.3 + (y % 2) as f32 * 0.15, 0.1 + y as f32 * 0.2, 0.0)
        };
        let s = Shards { pieces: (0..60).map(|k| brick(at(k), half * 1.3)).collect(), ..Default::default() };
        let chips: Vec<_> = (0u32..).zip(&s.pieces).map(|(k, p)| (k, p.mid, p.volume * 2400.0)).collect();
        let mut p = Phys::default();
        let new = NewClump {
            id: 5,
            at: (Vec3::ZERO, Quat::IDENTITY),
            vel: Vec3::ZERO,
            spin: Vec3::ZERO,
            fixed: true,
            chips: &chips,
            shells: &Shells::new(&s),
            scale: Vec3::ONE,
            kind: 0,
            layer: "",
            kinds: &[],
        };
        let (body, own) = p.add_clump(&new);
        p.step(1.0 / 60.0, |_, _, _| {});
        let inner = |k: &usize| match (k % nx, k / nx) {
            (x, 0) => (3..8).contains(&x),
            (x, y) => y >= 3 && (2..9).contains(&x),
        };
        let out: Vec<_> = (0..60).filter(inner).map(|k| own[k]).collect();
        let slab = p.split_clump(body, &out, 5);
        let mut fast = 0.0f32;
        for _ in 0..90 {
            p.step(1.0 / 60.0, |_, _, _| {});
            let b = &p.w.bodies[slab];
            let speed = |c: &ColliderHandle| g(b.velocity_at_point(p.w.colliders[*c].translation())).length();
            fast = b.colliders().iter().map(speed).fold(fast, f32::max);
        }
        assert!(fast < 0.5, "the piece shoots out with {fast} m/s");
    }
}
