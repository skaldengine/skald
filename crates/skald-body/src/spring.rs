use crate::cloth::Cone;
use glam::{Quat, Vec3};
use serde::Deserialize;

const STEP: f32 = 1.0 / 120.0;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SpringDesc {
    pub bones: Vec<String>,
    pub stiff: f32,
    pub damping: f32,
    pub gravity: f32,
    pub air: f32,
    pub follow: f32,
    pub thick: f32,
    pub limit: f32,
}
impl Default for SpringDesc {
    fn default() -> Self {
        Self {
            bones: vec![],
            stiff: 0.5,
            damping: 0.35,
            gravity: 1.0,
            air: 0.5,
            follow: 0.3,
            thick: 0.015,
            limit: 70.0,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Link {
    pub up: Option<usize>,
    pub off: Vec3,
    pub tip: Vec3,
    pub inside: u32,
}
pub struct Around<'a> {
    pub dt: f32,
    pub scale: f32,
    pub unit: f32,
    pub wind: Vec3,
    pub afloat: f32,
    pub body: &'a [Cone],
    pub root: &'a dyn Fn(usize) -> (Quat, Vec3),
}
#[derive(Clone, Copy, Debug, Default)]
struct Bob {
    tip: Vec3,
    vel: Vec3,
    joint: Vec3,
    root: (Quat, Vec3),
    top: Quat,
}
#[derive(Clone, Debug, Default)]
pub struct Spring {
    bobs: Vec<Bob>,
    pub out: Vec<(Quat, Vec3)>,
}
impl Spring {
    pub fn reset(&mut self) {
        self.bobs.clear();
    }
    pub fn shift(&mut self, by: Vec3) {
        for b in &mut self.bobs {
            b.tip += by;
            b.joint += by;
            b.root.1 += by;
        }
        self.out.iter_mut().for_each(|o| o.1 += by);
    }
    fn start(&mut self, links: &[Link], a: &Around) {
        self.bobs.clear();
        self.out.clear();
        for (i, l) in links.iter().enumerate() {
            let root = l.up.map_or_else(|| (a.root)(i), |u| self.out[u]);
            let joint = root.1 + root.0 * (l.off * a.scale);
            let top = l.up.map_or(root.0, |u| self.bobs[u].top);
            self.bobs.push(Bob { tip: joint + root.0 * (l.tip * a.scale), vel: Vec3::ZERO, joint, root, top });
            self.out.push((root.0, joint));
        }
    }
    pub fn step(&mut self, links: &[Link], d: &SpringDesc, a: &Around) {
        let far = |(i, l): (usize, &Link)| {
            l.up.is_none() && self.bobs[i].root.1.distance(a.root_at(i)) > 1.5 * a.unit.max(0.2)
        };
        if self.bobs.len() != links.len() || links.iter().enumerate().any(far) {
            self.start(links, a);
            return;
        }
        if a.dt <= 0.0 {
            return;
        }
        let n = (a.dt / STEP).ceil().clamp(1.0, 8.0) as usize;
        let h = a.dt / n as f32;
        let roots: Vec<(Quat, Vec3)> =
            (0..links.len()).map(|i| if links[i].up.is_none() { (a.root)(i) } else { Default::default() }).collect();
        let turn = 2.0 + 38.0 * d.stiff.clamp(0.0, 1.0).powi(2);
        let law = Law {
            pull: turn * turn,
            keep: (-(1.0 + 18.0 * d.damping.max(0.0)) * h).exp(),
            fall: 9.81 * d.gravity * (1.0 - a.afloat),
            air: 1.4 * d.air + 4.0 * a.afloat,
            limit: d.limit.clamp(0.0, 175.0).to_radians(),
            h,
        };
        for s in 1..=n {
            let k = s as f32 / n as f32;
            for (i, l) in links.iter().enumerate() {
                let up = match l.up {
                    Some(u) => self.out[u],
                    None => {
                        let (x, y) = (self.bobs[i].root, roots[i]);
                        (x.0.slerp(y.0, k), x.1.lerp(y.1, k))
                    }
                };
                self.bobs[i].top = l.up.map_or(up.0, |u| self.bobs[u].top);
                self.out[i] = self.bobs[i].swing(l, up, d, a, &law);
            }
        }
        self.bobs.iter_mut().zip(&roots).zip(links).filter(|b| b.1.up.is_none()).for_each(|((b, r), _)| b.root = *r);
    }
}
impl Around<'_> {
    fn root_at(&self, i: usize) -> Vec3 {
        (self.root)(i).1
    }
}
struct Law {
    pull: f32,
    keep: f32,
    fall: f32,
    air: f32,
    limit: f32,
    h: f32,
}
impl Bob {
    fn swing(&mut self, l: &Link, up: (Quat, Vec3), d: &SpringDesc, a: &Around, w: &Law) -> (Quat, Vec3) {
        let joint = up.1 + up.0 * (l.off * a.scale);
        let rest = up.0 * (l.tip * a.scale);
        let long = rest.length().max(1e-5);
        let ride = joint - self.joint;
        self.joint = joint;
        let from = self.tip + ride * d.follow;
        let drift = ride * (1.0 - d.follow) / w.h;
        let hang = self.top * Vec3::NEG_Y;
        let held = hang.reject_from_normalized((self.top * l.tip).normalize_or(hang));
        let heavy = (Vec3::NEG_Y - held) * w.fall;
        let breeze = a.wind - self.vel - ride * d.follow / w.h;
        let force = (joint + rest - from) * w.pull + heavy + breeze * w.air;
        self.vel = drift + (self.vel - drift) * w.keep + force * w.h;
        let mut to = from + self.vel * w.h;
        for (_, c) in a.body.iter().enumerate().filter(|(k, _)| l.inside >> k & 1 == 0) {
            to += c.out_of(to, d.thick * a.unit);
        }
        let (mut dir, still) = ((to - joint).normalize_or(rest / long), rest / long);
        if dir.angle_between(still) > w.limit {
            let axis = still.cross(dir).normalize_or(still.any_orthonormal_vector());
            dir = Quat::from_axis_angle(axis, w.limit) * still;
        }
        let to = joint + dir * long;
        self.vel = (to - from) / w.h;
        self.tip = to;
        ((Quat::from_rotation_arc(still, dir) * up.0).normalize(), joint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn braid() -> Vec<Link> {
        let link = |up, off| Link { up, off, tip: Vec3::NEG_Y * 0.1, inside: 0 };
        vec![link(None, Vec3::Z * 0.12), link(Some(0), Vec3::NEG_Y * 0.1), link(Some(1), Vec3::NEG_Y * 0.1)]
    }
    fn run(s: &mut Spring, root: &dyn Fn(usize) -> (Quat, Vec3), dt: f32, d: &SpringDesc, body: &[Cone]) {
        let a = Around { dt, scale: 1.0, unit: 1.0, wind: Vec3::ZERO, afloat: 0.0, body, root };
        s.step(&braid(), d, &a);
    }
    #[test]
    fn at_rest_it_keeps_its_shape() {
        let (mut s, d) = (Spring::default(), SpringDesc::default());
        for _ in 0..120 {
            run(&mut s, &|_| (Quat::IDENTITY, Vec3::Y), 1.0 / 60.0, &d, &[]);
        }
        assert!(s.out.iter().all(|o| o.0.angle_between(Quat::IDENTITY) < 1e-3), "{:?}", s.out);
    }
    #[test]
    fn it_swings_on_when_the_world_is_moved() {
        let (mut a, mut b, d) = (Spring::default(), Spring::default(), SpringDesc::default());
        let by = Vec3::new(64.0, 0.0, -32.0);
        for k in 0..60 {
            let x = k as f32 / 60.0 * 4.0;
            let off = if k < 30 { Vec3::ZERO } else { by };
            if k == 30 {
                b.shift(by);
            }
            run(&mut a, &|_| (Quat::IDENTITY, Vec3::new(x, 1.0, 0.0)), 1.0 / 60.0, &d, &[]);
            run(&mut b, &|_| (Quat::IDENTITY, Vec3::new(x, 1.0, 0.0) + off), 1.0 / 60.0, &d, &[]);
            for (p, q) in a.bobs.iter().zip(&b.bobs) {
                assert!((p.tip + off).distance(q.tip) < 2e-3, "{k}: {} {}", p.tip, q.tip);
            }
        }
    }
    #[test]
    fn it_trails_behind_and_comes_back() {
        let (mut s, d) = (Spring::default(), SpringDesc { air: 0.0, ..Default::default() });
        let mut most: f32 = 0.0;
        for k in 0..240 {
            let x = (k as f32 / 60.0).min(0.5) * 6.0;
            run(&mut s, &|_| (Quat::IDENTITY, Vec3::new(x, 1.0, 0.0)), 1.0 / 60.0, &d, &[]);
            most = most.max(-(s.bobs[2].tip.x - x));
            for (b, l) in s.bobs.iter().zip(braid()) {
                assert!((b.tip.distance(b.joint) - l.tip.length()).abs() < 1e-4);
            }
        }
        assert!(most > 0.03, "it does not trail: {most} m");
        assert!((s.bobs[2].tip.x - 3.0).abs() < 0.01, "it does not come back: {}", s.bobs[2].tip.x);
    }
    #[test]
    fn it_hangs_down_when_the_body_bends() {
        let (mut s, d) = (Spring::default(), SpringDesc { stiff: 0.1, ..Default::default() });
        let bent = Quat::from_rotation_x(-1.2);
        for k in 0..240 {
            let q = Quat::IDENTITY.slerp(bent, (k as f32 / 60.0).min(1.0));
            run(&mut s, &|_| (q, Vec3::Y), 1.0 / 60.0, &d, &[]);
        }
        let stiff = Vec3::Y + bent * Vec3::new(0.0, -0.3, 0.12);
        assert!(s.bobs[2].tip.y < stiff.y - 0.05, "{} instead of below {}", s.bobs[2].tip.y, stiff.y);
    }
    #[test]
    fn it_stays_outside_the_body_at_any_rate() {
        let wall = [Cone::new(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.1, 0.1)];
        for rate in [20.0, 60.0, 144.0] {
            let (mut s, d) = (Spring::default(), SpringDesc { stiff: 0.1, ..Default::default() });
            for k in 0..(4.0 * rate) as usize {
                let q = Quat::from_rotation_x(0.6 * (k as f32 / rate).min(1.0));
                run(&mut s, &|_| (q, Vec3::Y), 1.0 / rate, &d, &wall);
            }
            let gap = s.bobs.iter().map(|b| wall[0].gap(b.tip)).fold(f32::MAX, f32::min);
            assert!(gap > -0.01, "{gap} m at {rate} frames per second");
        }
    }
}
