//! Licht von Sonne und Mond am Boden, wie es der Rest des Renderers als Schlüssellicht braucht. Rechnet dieselbe Luft
//! wie shaders/air.slang.
use super::{SkyDesc, astro::Bodies};
use glam::Vec3;
use skald_scene::weather::smooth;
use std::f32::consts::TAU;

const GROUND: f32 = 6360.0;
const TOP: f32 = 6460.0;
/// Beleuchtung durch die Sonne vor dem Eintritt in die Luft
const SUN: Vec3 = Vec3::new(14.0, 13.6, 13.1);
/// Der Mond ist in Wirklichkeit 400 000 mal schwächer. So viel heller zeigen ihn Filme, und das Auge glaubt es
const MOON: Vec3 = Vec3::new(0.62, 0.78, 1.0);

/// Tiefe der Sonne in Grad, bei der der Mond übernimmt
const SWAP: f32 = -3.2;

/// Was vom Licht in der Höhe `h` km ankommt, `y`: Sinus seiner Höhe über dem Horizont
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

/// Schlüssellicht und wie sich das Auge darauf einstellt
pub struct Key {
    pub dir: Vec3,
    /// Sinus der wahren Höhe. `dir` bleibt knapp über dem Horizont stehen
    pub y: f32,
    /// Vor der Luft und am Boden
    pub outside: Vec3,
    pub ground: Vec3,
    /// Was der Himmel dazu gibt, als Beleuchtung
    pub sky: f32,
    pub sun_light: Vec3,
    pub moon_light: Vec3,
    pub moon: bool,
    /// 0 Tag bis 1 Nacht
    pub night: f32,
    /// Faktor auf die Belichtung
    pub eye: f32,
}
/// `y`: Höhe der Kamera in Metern
pub fn key(s: &SkyDesc, b: &Bodies, haze: f32, y: f32) -> Key {
    // Über der Luft käme der Weg durch sie als Wurzel einer negativen Zahl heraus
    let h = ((s.altitude + y) * 1e-3).clamp(0.005, 99.0);
    // Der Halbmond ist viel dunkler als halb so hell
    let full = (0.5 - 0.5 * (b.age * TAU).cos()).powf(1.7);
    let (sun_light, moon_light) = (SUN * s.sun, MOON * s.moon * (0.03 + 0.97 * full));
    let deep = b.sun.y.asin().to_degrees();
    // In der Dämmerung gehört der Himmel der Sonne, der Mond blendet sich langsam ein. Erst wenn sie auch in 8 km Höhe
    // untergegangen ist, wechselt das Schlüssellicht: Bis dahin glühen die Wolken
    let moon = deep < SWAP;
    let (dir, outside) =
        if moon { (b.moon, moon_light * ((SWAP - deep) / 4.8).clamp(0.0, 1.0)) } else { (b.sun, sun_light) };
    let ground = outside * through(s, haze, h, dir.y);
    // Beide Teile treffen sich am Horizont mit derselben Steigung, sonst ruckt dort die Belichtung
    let sky = if deep > 0.0 { 0.238 + 1.9 * ((deep + 0.313) / 90.0).sqrt() } else { 0.35 * 10f32.powf(deep / 4.5) };
    let flat = dir.y.max(0.0).powf(0.35) * smooth(0.0, 0.05, dir.y);
    let all = ground.dot(Vec3::new(0.21, 0.72, 0.07)) * flat + sky + 0.05;
    let eye = (7.0 / all).powf(0.42).clamp(1.0, 4.6);
    // Am Horizont verlöscht das Licht in `through` von selbst, aber die Richtung bleibt brauchbar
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
    /// Je halbe Minute ändert sich das Licht nur wenig, auch wenn die Sonne versinkt und der Mond übernimmt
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
        // Im Winter steht der Vollmond hoch
        let k = at(0.0, 355.0);
        assert!(k.moon && k.night == 1.0 && k.ground.z > k.ground.x && k.eye > 1.5, "{} {}", k.ground, k.eye);
    }
}
