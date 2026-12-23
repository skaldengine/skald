//! Wind mit Böen und die Wege, die Regen, Flocken und Wolken mit ihm zurücklegen.
use super::Weather;
use crate::world::World;
use glam::{Vec2, Vec3};

/// So weit laufen die Wege, bis sie von vorn beginnen. Durch alle Kästen in rain.slang teilbar
const SPAN: f32 = 3072.0;
/// Fallgeschwindigkeit in m/s
pub const RAIN: f32 = 9.0;
const SNOW: f32 = 1.15;

impl Weather {
    pub(super) fn blow(&mut self, w: &World, dt: f32) {
        let (n, t) = (&self.now, w.clock());
        // Wellen ohne gemeinsamen Takt ergeben Böen, die niemand vorhersagt
        let fine = (t * 1.93 + (t * 0.23).sin() * 3.0).sin() * 0.3;
        let g = (t * 0.71).sin() * 0.45 + (t * 0.317 + 1.7).sin() * 0.55 + fine;
        self.gust = (g * 0.8 + 0.1).clamp(-0.6, 1.0) * n.gust;
        let turn = Vec2::from_angle(((t * 0.11).sin() * 0.7 + (t * 0.43).sin() * 0.3) * 0.22);
        self.wind = turn.rotate(self.dir) * n.wind * (1.0 + self.gust) * w.scene.env.wind;
        self.drift += self.wind * dt;
        // Im Zeitraffer eilen auch die Wolken
        let fast = w.scene.sky.as_ref().map_or(1.0, |s| (1.0 + s.speed.abs() * 1.2).min(30.0));
        self.cloud_move = self.dir * (4.0 + n.wind * 1.6) * fast;
        self.cloud_drift += self.cloud_move * dt;
        let fall = |v: f32, side: f32| Vec3::new(self.wind.x * side, -v, self.wind.y * side) * dt;
        let rain = self.rain_dir() * RAIN * dt;
        self.rain_path = (self.rain_path + rain) % SPAN;
        self.snow_path = (self.snow_path + fall(SNOW, 0.75)) % SPAN;
    }
    /// Richtung, in die der Regen fällt. Ohne die schnellen Böen, sonst müsste der Schutz dauernd neu gemessen werden
    pub(super) fn rain_dir(&self) -> Vec3 {
        let v = self.dir * (self.now.wind * 0.55).min(6.0);
        Vec3::new(v.x, -RAIN, v.y).normalize()
    }
}
