//! Teilchen in 2D. Dieselben Effekte wie in 3D, aber ohne die Karte: Wo ein Teilchen gerade ist, folgt aus seinem Stoß,
//! seiner Nummer und der Zeit. Festes und Wasser kennen sie hier nicht, und aus ihnen entstehen keine weiteren.
use super::view::{BLANK, Easel};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use skald_render::{Brush, EffectBatch, EffectKind, LOOK_HAZE, LOOK_SMOKE, S_ADD, S_DOT, SpriteGpu};
use std::f32::consts::TAU;

/// Mehr zeigt ein Bild nicht
const MOST: usize = 6000;

struct Dice(u32);
impl Dice {
    fn new(seed: u32, nr: u32) -> Self {
        Self(seed ^ nr.wrapping_mul(0x9E37_79B1))
    }
    /// 0 bis 1
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let w = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277_803_737);
        ((w >> 22) ^ w) as f32 / u32::MAX as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn cube(&mut self) -> Vec3 {
        Vec3::new(self.between(-1.0, 1.0), self.between(-1.0, 1.0), self.between(-1.0, 1.0))
    }
    fn ball(&mut self) -> Vec3 {
        let v = self.cube();
        v.normalize_or_zero() * v.length().min(1.0)
    }
}
/// Ein Teilchen, wie es jetzt aussieht
struct Spark {
    pos: Vec3,
    size: f32,
    color: [f32; 4],
}

/// Teilchen Nummer `nr` eines Stoßes, `age` Sekunden nach dessen Entstehung. `None`: vergangen
fn spark(b: &EffectBatch, k: &EffectKind, nr: u32, age: f32) -> Option<Spark> {
    let mut d = Dice::new(b.seed, nr);
    let back = d.roll();
    let place = match b.shape {
        0 => d.cube(),
        1 => d.ball(),
        _ => {
            let a = d.roll() * TAU;
            Vec3::new(a.cos(), a.sin(), 0.0)
        }
    } * Vec3::from(b.area);
    let mut vel = Vec3::from(b.vel) * d.between(0.72, 1.22) + d.ball() * b.spread;
    vel += place.normalize_or_zero() * b.outward * d.between(0.5, 1.2);
    let (life, z, turn) = (d.between(b.life[0], b.life[1]), d.roll(), d.roll() * TAU);
    let t = age + back * b.span;
    if t >= life {
        return None;
    }
    let rot = Quat::from_array(b.rot);
    let mut pos = Vec3::from(b.pos) + rot * place - Vec3::from(b.step) * back;
    pos += flown(rot * vel, k.gravity, k.drag, t);
    // Wirbel nur angedeutet: Jedes schwankt für sich
    let sway = Vec2::from_angle(turn + t * (1.0 + k.swirl_speed)) * k.swirl * 0.25 * t.min(1.0);
    let (c, grow) = k.over(t / life);
    let p = k.shade(d.roll());
    Some(Spark {
        pos: pos + sway.extend(0.0),
        size: (b.size[0] + (b.size[1] - b.size[0]) * z * z) * grow,
        color: [0, 1, 2, 3].map(|i| c[i] * b.tint[i] * p.get(i).copied().unwrap_or(1.0)),
    })
}
/// Weg nach `t` Sekunden mit Schwere und Luftwiderstand
fn flown(vel: Vec3, gravity: f32, drag: f32, t: f32) -> Vec3 {
    let g = Vec3::Y * -gravity;
    if drag < 1e-3 {
        return vel * t + g * t * t * 0.5;
    }
    let end = g / drag;
    end * t + (vel - end) * (1.0 - (-drag * t).exp()) / drag
}

impl World {
    /// Weiche Scheiben, im Pixelstil Punkte
    pub(super) fn sparks(&self, e: &mut Easel) {
        let layer = e.plane.desc.layer("").unwrap_or(0);
        let share = 1.0 - self.desk.fewer[1];
        // Kleiner als ein Punkt fiele eine Scheibe im Pixelstil meist zwischen die Mitten der Punkte
        let least = if e.fit.pixel { 0.75 } else { 0.5 } / e.fit.texels;
        let mut left = MOST;
        for (b, k, age) in self.fx.flying().filter(|f| f.1.look < LOOK_HAZE) {
            // Was selbst leuchtet, liegt nicht im Licht der Szene
            let hot = k.lit < 0.5 && k.look != LOOK_SMOKE;
            let n = ((b.count as f32 * share).ceil() as usize).min(left);
            left -= n;
            for s in (0..n as u32).filter_map(|i| spark(b, k, i, age)) {
                let (r, at) = (s.size.max(least), s.pos.truncate());
                let g = SpriteGpu {
                    pos: (at - e.at[layer]).into(),
                    ax: [r, 0.0],
                    ay: [0.0, r],
                    tint: s.color,
                    flags: S_DOT | if hot { S_ADD } else { 0 },
                    lit: if hot { 0.0 } else { 1.0 },
                    ..BLANK
                };
                e.put(layer, 1e3, at.y, Brush::Plain, g);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        effects::Library,
        fx::{Fx, FxDesc},
    };
    #[test]
    fn a_burst_of_a_script_flies_apart_and_glows() {
        let (mut fx, l) = (Fx::new(true), Library::plain());
        let d =
            FxDesc { kind: "funke".into(), spread: 4.0, life: 0.5, color: [4.0, 2.0, 0.6, 1.0], ..Default::default() };
        fx.burst(&l, &d, 26).unwrap();
        fx.step(&l, 0.1);
        let (b, k, age) = fx.flying().next().unwrap();
        let all: Vec<_> = (0..b.count).filter_map(|i| spark(b, k, i, age)).collect();
        assert_eq!(all.len(), 26);
        assert!(all.iter().all(|s| s.color[0] * s.color[3] > 1.0), "{:?}", all[0].color);
        assert!(all.iter().any(|s| s.pos.truncate().length() > 0.2));
    }
    #[test]
    fn falls_like_the_steps_of_the_card() {
        let (v, g, k) = (Vec3::new(3.0, 5.0, 0.0), 9.8, 1.4);
        let (mut p, mut s, dt) = (Vec3::ZERO, v, 1.0 / 2000.0);
        for _ in 0..2000 {
            s.y -= g * dt;
            s *= (-k * dt).exp();
            p += s * dt;
        }
        assert!(p.distance(flown(v, g, k, 1.0)) < 0.02, "{p} {}", flown(v, g, k, 1.0));
        assert!(flown(v, g, 0.0, 1.0).distance(Vec3::new(3.0, 0.1, 0.0)) < 1e-4);
    }
}
