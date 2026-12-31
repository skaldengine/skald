use super::{SkyDesc, astro::Bodies};
use glam::Vec3;
use skald_scene::weather::smooth;
use std::f32::consts::TAU;

const GROUND: f32 = 6360.0;
const TOP: f32 = 6460.0;
const SUN: Vec3 = Vec3::new(14.0, 13.6, 13.1);
const MOON: Vec3 = Vec3::new(0.62, 0.78, 1.0);

const SWAP: f32 = -3.2;

fn through(s: &SkyDesc, haze: f32, h: f32, y: f32) -> Vec3 {
    let r = GROUND + h;
    let horizon = -(1.0 - (GROUND / r).powi(2)).max(0.0).sqrt();
    let edge = ((y - horizon + 0.0055) / 0.011).clamp(0.0, 1.0);
    if edge <= 0.0 {
        return Vec3::ZERO;
    }
    let c = y.max(horizon + 1e-4);
    let way = -r * c + (r * r * (c * c - 1.0) + TOP * TOP).sqrt();
    let (n, mut sum) = (40, Vec3::ZERO);
    let dt = way / n as f32;
    for i in 0..n {
        let t = (i as f32 + 0.5) * dt;
        let h = (r * r + t * t + 2.0 * r * c * t).sqrt() - GROUND;
        sum += Vec3::new(5.802, 13.558, 33.1) * 1e-3 * (-h / 8.0).exp();
        sum += 8.396e-3 * (-h / 1.2).exp() * haze;
        sum += Vec3::new(0.650, 1.881, 0.085) * 1e-3 * (1.0 - (h - 25.0).abs() / 15.0).max(0.0) * s.ozone;
    }
    (-sum * dt).exp() * edge * edge * (3.0 - 2.0 * edge)
}

pub struct Key {
    pub dir: Vec3,
    pub y: f32,
    pub outside: Vec3,
    pub ground: Vec3,
    pub sky: f32,
    pub sun_light: Vec3,
    pub moon_light: Vec3,
    pub moon: bool,
    pub night: f32,
    pub eye: f32,
}
pub fn key(s: &SkyDesc, b: &Bodies, haze: f32, y: f32) -> Key {
    let h = ((s.altitude + y) * 1e-3).clamp(0.005, 99.0);
    let full = (0.5 - 0.5 * (b.age * TAU).cos()).powf(1.7);
    let (sun_light, moon_light) = (SUN * s.sun, MOON * s.moon * (0.03 + 0.97 * full));
    let deep = b.sun.y.asin().to_degrees();
    let moon = deep < SWAP;
    let (dir, outside) =
        if moon { (b.moon, moon_light * ((SWAP - deep) / 4.8).clamp(0.0, 1.0)) } else { (b.sun, sun_light) };
    let ground = outside * through(s, haze, h, dir.y);
    let sky = if deep > 0.0 { 0.238 + 1.9 * ((deep + 0.313) / 90.0).sqrt() } else { 0.35 * 10f32.powf(deep / 4.5) };
    let flat = dir.y.max(0.0).powf(0.35) * smooth(0.0, 0.05, dir.y);
    let all = ground.dot(Vec3::new(0.21, 0.72, 0.07)) * flat + sky + 0.05;
    let eye = (7.0 / all).powf(0.42).clamp(1.0, 4.6);
    let down = dir.y < 0.01;
    Key {
        dir: if down { Vec3::new(dir.x, 0.01, dir.z).normalize() } else { dir },
        y: dir.y,
        outside,
        ground,
        sky: sky + 0.05,
        sun_light,
        moon_light: moon_light * 0.9,
        moon,
        night: ((-4.0 - deep) / 10.0).clamp(0.0, 1.0),
        eye: 1.0 + (eye - 1.0) * s.adapt,
    }
}

#[cfg(test)]
mod tests {
    use super::{super::astro::bodies, *};
    fn at(time: f32, day: f32) -> Key {
        let s = SkyDesc { time, day, moon_phase: Some(0.5), ..Default::default() };
        key(&s, &bodies(&s), 1.0, 0.0)
    }
    #[test]
    fn evening_sun_is_red_and_weak() {
        let (noon, evening) = (at(12.0, 172.0).ground, at(19.4, 172.0).ground);
        assert!(noon.x > 9.0 && noon.z / noon.x > 0.7, "{noon}");
        assert!(evening.x < noon.x * 0.6 && evening.z / evening.x < 0.4, "{evening}");
    }
    #[test]
    fn light_comes_from_where_the_sun_stands() {
        for (day, time) in [(172.0, 12.0), (250.0, 16.6), (250.0, 18.0), (355.0, 9.0)] {
            let s = SkyDesc { time, day, latitude: 51.0, haze: 1.8, ..Default::default() };
            let (b, k) = (bodies(&s), key(&s, &bodies(&s), 1.8, 0.0));
            assert!(!k.moon && b.sun.y > 0.02 && k.dir.distance(b.sun) < 1e-5, "{time}: {} {}", k.dir, b.sun);
        }
    }
    #[test]
    fn light_never_jumps() {
        for day in [80.0, 172.0, 355.0] {
            let mut last = at(12.0, day);
            for i in 1..2880 {
                let k = at((12.0 + i as f32 / 120.0) % 24.0, day);
                let step = (k.ground - last.ground).abs().max_element();
                assert!(step < 0.45 && (k.eye - last.eye).abs() < 0.12, "day {day}, step {i}: {step} {}", k.eye);
                assert!(k.moon == last.moon || k.ground.max_element().max(last.ground.max_element()) < 0.01);
                last = k;
            }
        }
    }
    #[test]
    fn light_reaches_a_camera_above_the_air() {
        let s = SkyDesc { time: 6.0, day: 80.0, ..Default::default() };
        let k = key(&s, &bodies(&s), 1.0, 500_000.0);
        assert!(k.ground.is_finite() && k.eye.is_finite(), "{} {}", k.ground, k.eye);
    }
    #[test]
    fn the_moon_takes_over_at_night() {
        let k = at(0.0, 355.0);
        assert!(k.moon && k.night == 1.0 && k.ground.z > k.ground.x && k.eye > 1.5, "{} {}", k.ground, k.eye);
    }
}
