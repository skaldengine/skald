use super::{
    ClothDesc, Cone, Net, air,
    body::Part,
    net::{Feel, Tie},
    quad::pull,
};
use glam::{Quat, Vec3, Vec3A};

const STEP: f32 = 1.0 / 240.0;
const NEAR: f32 = 0.22;
const SPARE: f32 = 0.04;

const LOW: f32 = 0.6;
const PRESS: f32 = 0.012;
const WAKE: f32 = 0.32;
const PLAIN: f32 = 0.45;

pub struct Env<'a> {
    pub dt: f32,
    pub at: (Quat, Vec3),
    pub scale: f32,
    pub unit: f32,
    pub drape: Quat,
    pub lifted: &'a [Vec3A],
    pub body: &'a [Cone],
    pub wind: Vec3,
    pub gravity: Vec3,
    pub drag: f32,
    pub ground: &'a dyn Fn(f32, f32) -> (f32, Vec3),
    pub detail: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Cloth {
    pub p: Vec<Vec3A>,
    v: Vec<Vec3A>,
    air: Vec3A,
    flap: f32,
    wave: Vec<f32>,
    was: Vec<Vec3A>,
    at: (Quat, Vec3),
    raised: Vec<Vec3A>,
    lift: Vec<Vec3A>,
    body: Vec<Cone>,
    now: Vec<Part>,
    near: Vec<u32>,
    close: Vec<u32>,
}
impl Cloth {
    fn goal(net: &Net, e: &Env, at: (Quat, Vec3), i: usize) -> Vec3A {
        (at.1 + at.0 * (net.rest[i] * e.scale)).into()
    }
    pub fn reset(&mut self) {
        self.p.clear();
    }
    pub fn shift(&mut self, by: Vec3) {
        self.p.iter_mut().for_each(|p| *p += Vec3A::from(by));
        self.at.1 += by;
        self.body.iter_mut().for_each(|c| (c.a, c.b) = (c.a + by, c.b + by));
    }
    pub fn step(&mut self, net: &Net, d: &ClothDesc, e: &Env) {
        let n = net.rest.len();
        if self.p.len() != n {
            let up = |i: usize| e.lifted.get(i).copied().unwrap_or_default();
            self.p = (0..n).map(|i| Self::goal(net, e, e.at, i) + up(i)).collect();
            self.raised = e.lifted.to_vec();
            self.v = vec![Vec3A::ZERO; n];
            self.was = self.p.clone();
            self.at = e.at;
            self.body = e.body.to_vec();
        }
        if self.body.len() != e.body.len() {
            self.body = e.body.to_vec();
        }
        if e.dt > 1e-5 {
            self.follow(e, d.follow);
            self.look_around(net, e, d.thick * e.unit);
            let own = (e.at.1 - self.at.1) / e.dt;
            self.air = (e.wind + own.clamp_length_max(20.0) * WAKE).into();
            let flow = (Vec3::from(self.air) - own).length().min(15.0);
            self.flap = (self.flap + e.dt * (1.5 + 1.6 * flow)) % std::f32::consts::TAU;
            air::waves(self.flap, net.patches.len(), &mut self.wave);
            let want = (e.dt / STEP * e.detail.clamp(0.08, 1.0)).ceil().clamp(1.0, 16.0) as u32;
            let h = e.dt / want as f32;
            for k in 0..want {
                self.small_step(net, d, e, h, k as f32 / want as f32, (k + 1) as f32 / want as f32);
            }
            self.calm(net, e.dt);
        }
        self.at = e.at;
        self.raised.clear();
        self.raised.extend_from_slice(e.lifted);
        self.body.copy_from_slice(e.body);
    }
    fn follow(&mut self, e: &Env, share: f32) {
        let turn = Quat::IDENTITY.slerp(e.at.0 * self.at.0.inverse(), share);
        let (from, by) = (Vec3A::from(self.at.1), Vec3A::from((e.at.1 - self.at.1) * share));
        for (p, v) in self.p.iter_mut().zip(&mut self.v) {
            *p = from + turn * (*p - from) + by;
            *v = turn * *v;
        }
    }
    fn look_around(&mut self, net: &Net, e: &Env, thick: f32) {
        let quick = self.v.iter().map(|v| v.length_squared()).fold(0.0, f32::max).sqrt() * e.dt;
        self.close.clear();
        self.close.resize(self.p.len(), 0);
        for (k, (a, b)) in e.body.iter().zip(&self.body).take(32).enumerate() {
            let moved = a.a.distance_squared(b.a).max(a.b.distance_squared(b.b)).sqrt();
            let far = (moved + quick + SPARE * e.unit).min(NEAR * e.unit) + thick;
            let (a, b) = (Part::new(a, a, 1.0, 1.0, far), Part::new(b, b, 1.0, 1.0, far));
            for (bits, p) in self.close.iter_mut().zip(&self.p) {
                *bits |= u32::from(a.reaches(*p) | b.reaches(*p)) << k;
            }
        }
        let fine = e.detail > PLAIN;
        self.near.clear();
        self.near.extend(net.feels.iter().map(|f| {
            let bits = f.at.iter().fold(0, |m, i| m | self.close[*i as usize]);
            if fine || f.n == 1 { bits } else { 0 }
        }));
    }
    fn small_step(&mut self, net: &Net, d: &ClothDesc, e: &Env, h: f32, from: f32, to: f32) {
        air::blow(net, &self.p, &mut self.v, (self.air, &self.wave), (d.weight, d.air), h);
        let slow = (-(0.25 + e.drag) * h).exp();
        let bone = (self.at.0.slerp(e.at.0, to), self.at.1.lerp(e.at.1, to));
        let fall = Vec3A::from(e.gravity) * h;
        self.was.copy_from_slice(&self.p);
        self.lift.clear();
        let both = e.lifted.iter().zip(&self.raised);
        self.lift.extend(both.map(|(now, was)| was.lerp(*now, to)));
        self.lift.resize(net.rest.len(), Vec3A::ZERO);
        for c in 0..net.cols {
            let top = c * net.rows;
            self.p[top] = Self::goal(net, e, bone, top) + self.lift[top];
            for i in top + 1..top + net.rows {
                self.v[i] = (self.v[i] + fall) * slow;
                self.p[i] += self.v[i] * h;
            }
        }
        let long = (net.drop.last().copied().unwrap_or(1.0) * e.scale).max(0.05);
        let soft = d.stretch / long / 9.81 / (h * h);
        let bend = 1.0 / (8.0 * 600f32.powf(d.stiff.clamp(0.0, 1.0))) / (h * h);
        let wide = d.wide.clamp(0.0, 1.0);
        for q in &net.quads {
            pull(&mut self.p, q, e.scale, if q.tie == Tie::Bend { bend } else { soft }, wide);
        }
        self.hold_back(net, d, e, bone);
        self.touch(net, d, e, (from, to));
        let (most, per) = (60.0 * e.unit, 1.0 / h);
        for ((v, p), was) in self.v.iter_mut().zip(&self.p).zip(&self.was) {
            *v = ((*p - *was) * per).clamp_length_max(most);
        }
    }
    fn hold_back(&mut self, net: &Net, d: &ClothDesc, e: &Env, bone: (Quat, Vec3)) {
        for c in 0..net.cols {
            let top = c * net.rows;
            let seam = Self::goal(net, e, bone, top) + self.lift[top];
            for i in top + 1..top + net.rows {
                let long = net.drop[i] * e.scale;
                let p = seam + (self.p[i] - seam).clamp_length_max(long * (1.0 + d.stretch));
                let mid = seam + Vec3A::from(e.drape * ((net.rest[i] - net.rest[top]) * e.scale));
                let mid = mid + self.lift[i] - self.lift[top];
                self.p[i] = mid + (p - mid).clamp_length_max(long * d.room);
            }
        }
    }
    fn touch(&mut self, net: &Net, d: &ClothDesc, e: &Env, (from, to): (f32, f32)) {
        let thick = d.thick * e.unit;
        self.now.clear();
        self.now.extend(self.body.iter().zip(e.body).map(|(a, b)| Part::new(a, b, from, to, thick)));
        for (f, near) in net.feels.iter().zip(&self.near).filter(|n| *n.1 != 0) {
            let mut left = *near;
            let mut p = middle(&self.p, f);
            while left != 0 {
                let k = left.trailing_zeros() as usize;
                left &= left - 1;
                if self.now[k].is_outside() {
                    let Some(by) = self.now[k].inward(p, e.at.1.into()) else { continue };
                    push(&mut self.p, f, by.clamp_length_max(PRESS * e.unit));
                    p = middle(&self.p, f);
                    continue;
                }
                let Some((deep, n, skin)) = self.now[k].inside(p) else { continue };
                let slip = p - middle(&self.was, f) - skin;
                let slip = slip - n * slip.dot(n);
                push(&mut self.p, f, n * deep - slip.clamp_length_max(d.rub * deep));
                p = middle(&self.p, f);
            }
        }
        if to < 1.0 {
            return;
        }
        let low = (e.ground)(e.at.1.x, e.at.1.z).0 + LOW * e.unit;
        for (i, p) in self.p.iter_mut().enumerate().filter(|(_, p)| p.y < low) {
            let (y, n) = (e.ground)(p.x, p.z);
            let deep = (y + thick - p.y) * n.y;
            if deep > 0.0 && !i.is_multiple_of(net.rows) {
                let n = Vec3A::from(n);
                let slip = *p - self.was[i];
                let slip = slip - n * slip.dot(n);
                *p += n * deep - slip.clamp_length_max(d.rub.max(0.2) * deep);
            }
        }
    }
    fn calm(&mut self, net: &Net, dt: f32) {
        let k = (3.0 * dt).min(0.25);
        for t in net.threads.iter().filter(|t| t.tie != Tie::Bend) {
            let (a, b) = (t.a as usize, t.b as usize);
            let d = (self.v[b] - self.v[a]) * k;
            self.v[a] += d * t.free[0];
            self.v[b] -= d * t.free[1];
        }
    }
}
fn middle(p: &[Vec3A], f: &Feel) -> Vec3A {
    let at = |k: usize| p[f.at[k] as usize];
    match f.n {
        1 => at(0),
        2 => (at(0) + at(1)) * 0.5,
        _ => (at(0) + at(1) + at(2) + at(3)) * 0.25,
    }
}
fn push(p: &mut [Vec3A], f: &Feel, by: Vec3A) {
    let by = by * f.share;
    (0..f.n).filter(|k| f.free >> k & 1 == 1).for_each(|k| p[f.at[k as usize] as usize] += by);
}
