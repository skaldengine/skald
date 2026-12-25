use super::{astro, light};
use crate::world::World;
use glam::Vec3;
use skald_scene::weather::smooth;
use std::f32::consts::PI;

const BLUE: Vec3 = Vec3::new(0.62, 1.0, 1.9);

#[derive(Clone, Copy, Default)]
pub struct Day {
    pub to: Vec3,
    pub sun: Vec3,
    pub sky: Vec3,
    pub exposure: f32,
}
impl World {
    pub(crate) fn day(&self) -> Day {
        let (env, now) = (&self.scene.env, &self.weather.now);
        let cover = if self.scene.weather.is_some() {
            0.9 * smooth(0.5, 0.95, now.clouds) * now.density.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let Some(s) = &self.scene.sky else {
            let (a, h) = (env.sun_angle.to_radians(), env.sun_height.to_radians());
            return Day {
                to: Vec3::new(a.cos() * h.cos(), h.sin(), a.sin() * h.cos()),
                sun: Vec3::from(env.sun_color) * env.sun_strength * (1.0 - cover),
                sky: (Vec3::from(env.zenith) + Vec3::from(env.horizon)) * 0.5 * env.sky,
                exposure: env.exposure,
            };
        };
        let haze = s.haze * if self.scene.weather.is_some() { now.haze } else { 1.0 };
        let k = light::key(s, &astro::bodies(s), haze, 0.0);
        let open = env.sky.clamp(0.0, 1.0);
        let blue = BLUE.lerp(Vec3::ONE, cover) * k.sky / PI * env.sky.max(0.0);
        Day {
            to: k.dir,
            sun: k.ground * open * (1.0 - cover),
            sky: blue + k.ground * open * cover * 0.1,
            exposure: env.exposure * (1.0 + (k.eye - 1.0) * open),
        }
    }
    pub(crate) fn murk(&self, y: f32) -> f32 {
        let fog = self.scene.env.fog;
        let Some(d) = &self.scene.weather else { return fog };
        let h = (y - d.bank_level) / d.bank_height.max(1.0);
        let bank = if (-4.0..1.0).contains(&h) {
            0.6 * smooth(1.0, -0.25, h) * self.weather.bank(d, self.scene.sky.as_ref())
        } else {
            0.0
        };
        fog + self.weather.now.fog * d.below(y) + bank
    }
}
