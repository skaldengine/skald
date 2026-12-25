use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FollowDesc {
    pub who: String,
    pub offset: [f32; 2],
    pub dead: [f32; 2],
    pub ahead: f32,
    pub lag: [f32; 2],
    pub on_landing: bool,
    pub margin: f32,
    pub farthest: f32,
}
impl Default for FollowDesc {
    fn default() -> Self {
        Self {
            who: String::new(),
            offset: [0.0, 1.0],
            dead: [1.0, 1.5],
            ahead: 1.5,
            lag: [0.10, 0.16],
            on_landing: false,
            margin: 2.0,
            farthest: 2.0,
        }
    }
}
impl FollowDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.dead.iter().all(|d| *d >= 0.0), "canvas.follow.dead cannot be negative");
        ensure!(self.lag.iter().all(|d| *d >= 0.0), "canvas.follow.lag cannot be negative");
        ensure!(self.margin >= 0.0, "canvas.follow.margin cannot be negative");
        ensure!(self.farthest >= 1.0, "canvas.follow.farthest is at least 1, which keeps the zoom");
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Follow {
    aim: Vec2,
    lead: f32,
    begun: bool,
}
impl Follow {
    pub fn jump(&mut self) {
        self.begun = false;
    }
    pub fn widen(&self, now: f32, want: f32, dt: f32) -> f32 {
        if !self.begun || (want - now).abs() < 0.002 { want } else { now + (want - now) * ease(0.25, dt) }
    }
    pub fn shift(&mut self, by: Vec2) {
        self.aim += by;
    }
    pub fn step(&mut self, d: &FollowDesc, at: Vec2, to: Vec2, vel: Vec2, ground: bool, dt: f32) -> Vec2 {
        let to = to + Vec2::from(d.offset);
        if !self.begun {
            (self.begun, self.aim, self.lead) = (true, to, 0.0);
            return to;
        }
        let half = Vec2::from(d.dead) * 0.5;
        let off = to - self.aim;
        self.aim.x += off.x - off.x.clamp(-half.x, half.x);
        let calm = d.on_landing && !ground && off.y.abs() < half.y * 2.0 + 1.0;
        if !calm {
            self.aim.y += off.y - off.y.clamp(-half.y, half.y);
            if d.on_landing && ground {
                self.aim.y = to.y;
            }
        }
        let want = if vel.x.abs() > 0.5 { d.ahead * vel.x.signum() } else { self.lead };
        self.lead += (want - self.lead) * ease(0.35, dt);
        let goal = self.aim + Vec2::X * self.lead;
        at + (goal - at) * Vec2::new(ease(d.lag[0], dt), ease(d.lag[1], dt))
    }
}
fn ease(half: f32, dt: f32) -> f32 {
    if half <= 0.0 { 1.0 } else { 1.0 - 0.5f32.powf(dt / half) }
}
pub fn inside(at: Vec2, half: Vec2, b: [f32; 4]) -> Vec2 {
    let one =
        |v: f32, h: f32, lo: f32, hi: f32| if hi - lo <= h * 2.0 { (lo + hi) * 0.5 } else { v.clamp(lo + h, hi - h) };
    Vec2::new(one(at.x, half.x, b[0], b[2]), one(at.y, half.y, b[1], b[3]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stands_still_inside_the_dead_zone() {
        let d = FollowDesc { offset: [0.0; 2], dead: [2.0, 2.0], ahead: 0.0, ..Default::default() };
        let mut f = Follow::default();
        let mut at = f.step(&d, Vec2::ZERO, Vec2::ZERO, Vec2::ZERO, true, 0.016);
        for _ in 0..60 {
            at = f.step(&d, at, Vec2::new(0.9, -0.9), Vec2::ZERO, true, 0.016);
        }
        assert!(at.length() < 1e-4, "{at}");
        for _ in 0..200 {
            at = f.step(&d, at, Vec2::new(3.0, 0.0), Vec2::ZERO, true, 0.016);
        }
        assert!((at.x - 2.0).abs() < 1e-2, "{at}");
    }
    #[test]
    fn moves_back_for_several_and_returns_to_the_exact_zoom() {
        let d = FollowDesc::default();
        let mut f = Follow::default();
        assert_eq!(f.widen(1.0, 1.8, 0.016), 1.8);
        f.step(&d, Vec2::ZERO, Vec2::ZERO, Vec2::ZERO, true, 0.016);
        let mut w = f.widen(1.8, 1.0, 0.016);
        assert!(w > 1.7 && w < 1.8, "{w}");
        for _ in 0..300 {
            w = f.widen(w, 1.0, 0.016);
        }
        assert_eq!(w, 1.0);
    }
    #[test]
    fn the_picture_stays_inside_the_bounds() {
        let b = [0.0, 0.0, 30.0, 8.0];
        assert_eq!(inside(Vec2::new(1.0, 20.0), Vec2::new(10.0, 6.0), b), Vec2::new(10.0, 4.0));
        assert_eq!(inside(Vec2::new(29.0, 4.0), Vec2::new(10.0, 2.0), b).x, 20.0);
    }
}
