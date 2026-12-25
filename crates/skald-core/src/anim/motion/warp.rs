use super::{super::animator::Animator, mixer::wrap_rad};
use glam::Vec3;
use skald_asset::motion::Spot;

#[derive(Clone, Copy, Debug)]
pub struct Warp {
    pub to: Vec3,
    pub yaw: Option<f32>,
    pub from: f32,
    pub until: f32,
    pub most: f32,
    pub paid: Vec3,
}

impl Animator {
    pub fn bend_way(&mut self, step: Spot, at: Spot, scale: f32, dt: f32) -> Spot {
        let Some(w) = self.warp else { return step };
        let Some(l) = self.layers.last().filter(|l| !l.out) else {
            self.warp = None;
            return step;
        };
        if l.t < w.from {
            return step;
        }
        let (now, left) = (l.t - dt * l.speed, (w.until - l.t) / l.speed.max(0.01));
        let own = l.clip.travel(now, w.until);
        let own = Spot { pos: own.pos * scale, ..own };
        let need = at.to(Spot { pos: w.to, yaw: w.yaw.unwrap_or(at.yaw + own.yaw) });
        let share = (dt / (left + dt).max(1e-4)).clamp(0.0, 1.0);
        let all = w.paid + at.turn() * (need.pos - own.pos).with_y(0.0);
        let more = (all.clamp_length_max(w.most) - w.paid) * share;
        self.warp = (left > 0.0).then_some(Warp { paid: w.paid + more, ..w });
        let more = at.turn().inverse() * more;
        Spot { pos: step.pos + more, yaw: step.yaw + wrap_rad(need.yaw - own.yaw) * share }
    }
    pub fn arrive(&mut self, t: f32, secs: f32) {
        if let Some(l) = self.layers.last_mut().filter(|l| !l.out && t > l.t) {
            l.rush = Some((t, l.speed));
            l.speed = ((t - l.t) / secs.max(0.02)).clamp(0.1, 6.0);
        }
    }
}
impl Animator {
    pub fn left(&self) -> Option<f32> {
        let l = self.layers.last().filter(|l| !l.out)?;
        let to = |a: f32, b: f32, s: f32| (b - a).max(0.0) / s.max(0.01);
        Some(match l.rush {
            Some((t, s)) => to(l.t, t, l.speed) + to(t, l.clip.len, s),
            None => to(l.t, l.clip.len, l.speed),
        })
    }
    pub fn guide(&mut self, root: Vec3, at: Vec3, yaw: &mut f32, scale: f32, dt: f32) -> Vec3 {
        let turned = std::mem::take(&mut self.turned);
        if turned == 0.0 && self.warp.is_none() {
            return root;
        }
        let s = self.bend_way(Spot { pos: root, yaw: turned }, Spot { pos: at, yaw: yaw.to_radians() }, scale, dt);
        *yaw += s.yaw.to_degrees();
        Spot { pos: Vec3::ZERO, yaw: -s.yaw }.turn() * s.pos
    }
}
