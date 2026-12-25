use super::{
    super::{
        animator::{Animator, Frame},
        math::{damp, smooth},
    },
    BodyDesc,
    inertia::Off,
    map::RigMap,
    source::Drive,
};
use glam::{Quat, Vec2, Vec3};
use skald_asset::motion::{BonePose, Human as H, Spot};

const LEAN: f32 = 0.24;
const SIDE: f32 = 70.0;
const HIGH: f32 = 50.0;

const BRISK: f32 = 0.35;

#[derive(Clone, Default)]
pub(super) struct Body {
    pub desc: BodyDesc,
    lean: Vec2,
    push: Off,
    vel: Vec3,
    pub slope: f32,
    pub stride: f32,
}
impl Body {
    pub fn new() -> Self {
        Self { stride: 1.0, ..Self::default() }
    }
    pub fn step(&mut self, d: &Drive, way: Spot, jump: bool) {
        if jump || d.dt < 1e-5 {
            (self.vel, self.push, self.lean, self.stride) = (d.vel, Off::default(), Vec2::ZERO, 1.0);
            return;
        }
        let speed = d.vel.length();
        let turned = Quat::from_rotation_y(-d.turn * d.dt) * self.vel;
        let a = ((d.vel - turned) / d.dt).clamp_length_max(14.0);
        self.vel = d.vel;
        self.push.x += (a - self.push.x) * damp(9.0, d.dt);
        let steep = if speed > 0.4 { d.up.atan2(speed).to_degrees().clamp(-40.0, 40.0) } else { 0.0 };
        self.slope += (steep - self.slope) * damp(5.0, d.dt);
        let own = way.pos.length() / d.dt;
        let ratio = if own > 0.5 && speed > 0.5 { (speed / own).clamp(0.6, 1.4) } else { 1.0 };
        self.stride += (1.0 + (ratio - 1.0) * self.desc.stride - self.stride) * damp(8.0, d.dt);
    }
    pub fn brisk(&self) -> f32 {
        let steep = ((self.slope.abs() - 6.0) / 18.0).clamp(0.0, 1.0);
        BRISK * smooth(steep) * self.desc.slope.clamp(0.0, 1.0) * self.desc.stride.clamp(0.0, 1.0)
    }
    pub fn low(&self) -> f32 {
        let down = (-self.slope - 4.0).clamp(0.0, 40.0).to_radians().tan();
        1.0 / (1.0 + 2.2 * down * self.desc.slope.clamp(0.0, 1.0))
    }
    pub fn tilt(&mut self, p: &mut BonePose, dt: f32, grounded: bool) {
        if p.rot.len() != H::COUNT {
            return;
        }
        let k = if grounded { 1.0 } else { 0.0 };
        let a = self.push.x * (self.desc.lean * 0.45 / 9.81);
        let hill = self.slope.to_radians() * self.desc.slope * if self.slope > 0.0 { 0.30 } else { 0.22 };
        let goal = Vec2::new(a.z - hill, -a.x).clamp_length_max(LEAN) * k;
        self.lean += (goal - self.lean) * damp(10.0, dt);
        if self.lean.length_squared() < 1e-6 {
            return;
        }
        let q = Quat::from_scaled_axis(Vec3::new(self.lean.x, 0.0, self.lean.y));
        p.root = q * p.root;
        p.rot[H::HIPS] = (q * p.rot[H::HIPS]).normalize();
        let chest = p.rot[H::HIPS] * p.rot[H::SPINE] * p.rot[H::CHEST];
        let back = Quat::IDENTITY.slerp(q.inverse(), 0.6);
        p.rot[H::NECK] = (chest.inverse() * back * chest * p.rot[H::NECK]).normalize();
    }
    pub fn lean_degrees(&self) -> f32 {
        self.lean.length().to_degrees()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub to: Vec3,
    pub hand: usize,
    pub w: f32,
    pub goal: f32,
    pub fade: f32,
}

pub(in super::super) fn swing(g: &mut [(Quat, Vec3)], parent: &[i32], b: usize, q: Quat) {
    if b >= 512 {
        return;
    }
    let at = g[b].1;
    let mut on = [0u64; 8];
    on[b >> 6] |= 1 << (b & 63);
    for i in b..g.len().min(512) {
        let p = parent[i];
        if i != b && (p < 0 || on[p as usize >> 6] >> (p & 63) & 1 == 0) {
            continue;
        }
        on[i >> 6] |= 1 << (i & 63);
        g[i] = ((q * g[i].0).normalize(), at + q * (g[i].1 - at));
    }
}
fn at_most(q: Quat, most: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    let a = q.to_scaled_axis();
    Quat::from_scaled_axis(a.clamp_length_max(most))
}

impl Animator {
    pub fn aim_at(&mut self, to: Vec3, hand: usize, weight: f32, fade: f32) {
        self.motion();
        let w = self.aim.filter(|a| a.hand == hand).map_or(0.0, |a| a.w);
        self.aim = Some(Aim { to, hand, w, goal: weight, fade: fade.max(0.01) });
    }
    pub fn aim_on(&mut self, to: Vec3) -> bool {
        let Some(a) = self.aim.as_mut().filter(|a| a.goal > 0.0) else { return false };
        a.to = to;
        true
    }
    pub fn drop_aim(&mut self, fade: f32) {
        if let Some(a) = &mut self.aim {
            (a.goal, a.fade) = (0.0, fade.max(0.01));
        }
    }
    pub fn bound(&self) -> bool {
        self.aim.is_some() || self.warp.is_some() || self.motion.as_ref().is_some_and(|m| m.led_hands())
    }
    pub(super) fn sight(&mut self, f: &Frame) {
        let Some(a) = &mut self.aim else {
            self.aims *= 1.0 - damp(8.0, f.dt);
            return;
        };
        a.w += (a.goal - a.w).clamp(-f.dt / a.fade, f.dt / a.fade);
        if a.w <= 0.0 && a.goal <= 0.0 {
            self.aim = None;
            return;
        }
        let from = f.root(Vec3::Y * 1.4 * f.u);
        let d = f.ry.inverse() * (a.to - from);
        let side = d.x.atan2(-d.z).to_degrees().clamp(-SIDE, SIDE);
        let high = d.y.atan2(d.with_y(0.0).length()).to_degrees().clamp(-HIGH, HIGH);
        self.aims += (Vec2::new(side, high) - self.aims) * damp(16.0, f.dt);
    }
    pub(super) fn take_aim(&mut self, f: &Frame, map: &RigMap) {
        let Some(a) = self.aim else { return };
        let get = |i: usize| map.bone[i];
        let (Some(spine), Some(chest), Some(arm), Some(hand)) =
            (get(H::SPINE), get(H::CHEST), get(H::ARM[a.hand]), get(H::HAND[a.hand]))
        else {
            return;
        };
        let w = super::super::math::smooth(a.w);
        let parent = &f.rig.parent;
        let to = f.root(Vec3::Y * 1.4 * f.u);
        let (yaw, pitch) = (-self.aims.x.to_radians(), self.aims.y.to_radians());
        let line = f.ry * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Vec3::NEG_Z;
        let mark = to + line * (a.to - to).length().max(1.0 * f.u);
        for (bone, share, most) in [(spine, 0.35, 0.6), (chest, 0.6, 0.7), (arm, 1.0, 1.3), (arm, 1.0, 0.4)] {
            let (q, p) = self.global[hand];
            let (now, want) = (q * Vec3::NEG_Z, (mark - p).normalize_or(line));
            let turn = at_most(Quat::from_rotation_arc(now, want), most);
            swing(&mut self.global, parent, bone, Quat::IDENTITY.slerp(turn, share * w));
        }
    }
    pub(super) fn stretch_to(&mut self, f: &Frame, map: &RigMap, k: usize, to: Vec3, w: f32) {
        let get = |i: usize| map.bone[i];
        let (Some(spine), Some(chest), Some(arm)) = (get(H::SPINE), get(H::CHEST), get(H::ARM[k])) else { return };
        let l = &f.rig.arm[k];
        let long = (l.la + l.lb) * f.i.scale * 0.96;
        for (bone, most) in [(spine, 0.45), (chest, 0.35)] {
            let (at, from) = (self.global[bone].1, self.global[arm].1);
            let (a, b) = (from - at, to - at);
            let miss = to.distance(from) - long;
            if miss <= 0.0 || a.length_squared() < 1e-6 {
                return;
            }
            let full = Quat::from_rotation_arc(a.normalize(), b.normalize_or(Vec3::Y));
            let gain = (to.distance(from) - to.distance(at + full * a)).max(1e-3);
            let q = at_most(Quat::IDENTITY.slerp(full, (miss / gain).min(1.0)), most);
            swing(&mut self.global, &f.rig.parent, bone, Quat::IDENTITY.slerp(q, w));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swinging_moves_only_what_hangs_there() {
        let i = Quat::IDENTITY;
        let mut g = vec![(i, Vec3::ZERO), (i, Vec3::Y), (i, Vec3::Y * 2.0), (i, Vec3::X), (i, Vec3::Y * 3.0)];
        swing(&mut g, &[-1, 0, 1, 0, 2], 1, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
        assert!(g[4].1.distance(Vec3::new(-2.0, 1.0, 0.0)) < 1e-5 && g[3].1 == Vec3::X && g[1].1 == Vec3::Y);
    }
    #[test]
    fn a_body_with_more_bones_than_there_is_room_for_is_left_alone() {
        let mut g = vec![(Quat::IDENTITY, Vec3::ZERO); 600];
        let parent: Vec<i32> = (-1..599).collect();
        swing(&mut g, &parent, 550, Quat::from_rotation_z(1.0));
        assert!(g.iter().all(|b| b.0 == Quat::IDENTITY));
    }
    #[test]
    fn steep_ways_take_short_low_steps() {
        let on = |slope: f32| Body { slope, ..Body::new() };
        assert_eq!((on(0.0).brisk(), on(0.0).low()), (0.0, 1.0));
        assert!(on(20.0).low() == 1.0 && on(20.0).brisk() > 0.2 && on(-20.0).brisk() > 0.2);
        assert!(on(-30.0).low() < 0.5 && on(-10.0).low() > 0.7);
    }
    #[test]
    fn leans_into_a_start_and_against_a_hill() {
        let s = skald_asset::motion::Skeleton::human();
        let mut b = Body::new();
        let mut v = 0.0;
        for _ in 0..20 {
            v += 0.1;
            let d = Drive { dt: 1.0 / 60.0, vel: Vec3::NEG_Z * v, grounded: true, ..Default::default() };
            b.step(&d, Spot { pos: Vec3::NEG_Z * v / 60.0, yaw: 0.0 }, false);
            let mut p = BonePose::rest(&s);
            b.tilt(&mut p, 1.0 / 60.0, true);
        }
        let mut p = BonePose::rest(&s);
        b.tilt(&mut p, 1.0 / 60.0, true);
        assert!(p.root.z < -0.03, "{}", p.root);
        assert!((b.stride - 1.0).abs() < 0.01);
    }
}
