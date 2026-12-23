//! Werte der Entwicklung für die Karte. Gegenstück: `Develop` in shaders/develop_types.slang
use crate::{CURVE, Env, Tone, View, curve};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec3};
use skald_gpu::Cmd;
use std::collections::HashMap;

pub const NONE: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DevelopGpu {
    strength: f32,
    min: f32,
    max: f32,
    to_light: f32,
    to_dark: f32,
    skip: [f32; 2],
    pad: f32,
    zones: [f32; 12],
    pub local_map: u32,
    highlights: f32,
    shadows: f32,
    detail: f32,
    pub table: u32,
    bloom: f32,
    spread: f32,
    dirt: f32,
    pub dirt_map: u32,
    pub glare_map: u32,
    flares: f32,
    streak: f32,
    streak_color: [f32; 4],
    recipe: Recipe,
    curves: u64,
    blur: [f32; 2],
    blades: f32,
    turn: f32,
    cats_eye: f32,
    squeeze: f32,
}
/// Alles, wovon die Farbtabelle abhängt
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct Recipe {
    balance: [[f32; 4]; 3],
    tones: [[f32; 4]; 3],
    split: [f32; 2],
    vibrance: f32,
    lut_strength: f32,
    lut: [u32; 2],
    lut_mix: f32,
    contrast: f32,
    lift: [f32; 3],
    saturation: f32,
}
pub type Curves = [[f32; CURVE]; 4];

impl DevelopGpu {
    pub fn new(cmd: &Cmd, v: &View, recipe: Recipe, curves: &Curves) -> Self {
        let (e, l) = (&v.env, &v.cam.lens);
        let (m, g) = (&e.meter, &e.glare);
        let mut zones = [0.0; 12];
        zones[..9].copy_from_slice(&m.zones.map(|z| z.max(0.0)));
        if zones.iter().all(|z| *z <= 0.0) {
            zones = [1.0; 12];
        }
        let min = m.min.max(0.01);
        // Drinnen gewöhnt sich das Auge an weit weniger Licht
        let max = m.max.max(min);
        let max = max * (m.indoor.max(max) / max).powf(v.indoor_at(v.cam.pos));
        Self {
            strength: m.strength.clamp(0.0, 1.0),
            min,
            max,
            to_light: m.to_light.max(0.0),
            to_dark: m.to_dark.max(0.0),
            skip: m.skip.map(|s| s.clamp(0.0, 0.49)),
            pad: 0.0,
            zones,
            local_map: NONE,
            highlights: e.regions.highlights.clamp(0.0, 5.0),
            shadows: e.regions.shadows.clamp(0.0, 5.0),
            detail: e.regions.detail.clamp(0.0, 3.0),
            table: NONE,
            bloom: g.bloom.clamp(0.0, 1.0),
            spread: g.spread.clamp(0.0, 0.95),
            dirt: g.dirt.max(0.0),
            dirt_map: NONE,
            glare_map: NONE,
            flares: g.flares.max(0.0),
            streak: g.streak.max(0.0),
            streak_color: [g.streak_color[0], g.streak_color[1], g.streak_color[2], 0.0],
            recipe,
            curves: cmd.data(curves),
            blur: l.blur(v.cam.aperture, v.cam.fov, v.cam.focus),
            blades: l.blades as f32,
            turn: l.turn.to_radians(),
            cats_eye: l.cats_eye.clamp(0.0, 1.0),
            squeeze: l.squeeze.clamp(0.5, 3.0),
        }
    }
}
impl Recipe {
    pub fn new(e: &Env, luts: &HashMap<String, (u32, u64)>) -> Self {
        let g = &e.grade;
        let find = |n: &str| luts.get(n).map_or(NONE, |l| l.0);
        let first = find(&g.lut);
        let (next, lut_mix) = g.next.as_ref().map_or((first, 0.0), |(n, k)| (find(n), k.clamp(0.0, 1.0)));
        let m = balance(g.temperature, g.tint).transpose();
        Self {
            balance: [m.x_axis, m.y_axis, m.z_axis].map(|r| r.extend(0.0).into()),
            tones: [&g.shadows, &g.mids, &g.highlights].map(tone),
            split: g.split,
            vibrance: g.vibrance,
            lut_strength: g.lut_strength.clamp(0.0, 1.0),
            lut: [first, next],
            lut_mix,
            contrast: e.contrast,
            lift: e.lift,
            saturation: e.saturation,
        }
    }
}
pub fn curves(e: &Env) -> Curves {
    let g = &e.grade;
    [&g.curve, &g.red, &g.green, &g.blue].map(|p| curve(p))
}
fn tone(t: &Tone) -> [f32; 4] {
    let c = Vec3::from(t.color) * t.stops.exp2();
    [c.x, c.y, c.z, t.saturation.max(0.0)]
}

/// Weißabgleich: Licht dieser Farbtemperatur wird weiß (von Kries im Raum von Bradford)
fn balance(kelvin: f32, tint: f32) -> Mat3 {
    // Rec. 709 nach XYZ, XYZ nach Zapfen
    let xyz = Mat3::from_cols_array(&[0.4124, 0.2126, 0.0193, 0.3576, 0.7152, 0.1192, 0.1805, 0.0722, 0.9505]);
    let brad = Mat3::from_cols_array(&[0.8951, -0.7502, 0.0389, 0.2664, 1.7135, -0.0685, -0.1614, 0.0367, 1.0296]);
    let to = brad * xyz;
    let gain = (brad * white(6500.0)) / (brad * white(kelvin));
    let m = to.inverse() * Mat3::from_diagonal(gain) * to;
    let green = (-0.35 * tint).exp2();
    let m = Mat3::from_diagonal(Vec3::new(1.0, green, 1.0)) * m;
    // Graues bleibt gleich hell
    let grey = m * Vec3::ONE;
    m * (1.0 / grey.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(0.05))
}
/// Farbe eines glühenden Körpers in XYZ, Helligkeit 1 (Kim 2002)
fn white(kelvin: f32) -> Vec3 {
    let t = 1000.0 / kelvin.clamp(1700.0, 25000.0);
    let x = if t > 0.25 {
        ((-0.2661239 * t - 0.234_358_9) * t + 0.8776956) * t + 0.179910
    } else {
        ((-3.025_847 * t + 2.107_038) * t + 0.2226347) * t + 0.240390
    };
    let y = if t > 0.45 {
        ((-1.1063814 * x - 1.348_110_2) * x + 2.185_558_3) * x - 0.20219683
    } else if t > 0.25 {
        ((-0.9549476 * x - 1.374_185_9) * x + 2.091_370_1) * x - 0.16748867
    } else {
        ((3.081_758 * x - 5.873_387) * x + 3.751_13) * x - 0.37001483
    };
    Vec3::new(x / y, 1.0, (1.0 - x - y) / y)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn higher_kelvin_is_warmer() {
        let at = |k, t| balance(k, t) * Vec3::ONE;
        assert!((at(6500.0, 0.0) - Vec3::ONE).abs().max_element() < 1e-3);
        let (warm, cold) = (at(9000.0, 0.0), at(4000.0, 0.0));
        assert!(warm.x > 1.0 && warm.z < 1.0, "{warm}");
        assert!(cold.x < 1.0 && cold.z > 1.0, "{cold}");
        let magenta = at(6500.0, 1.0);
        assert!(magenta.y < magenta.x);
    }
    #[test]
    fn matches_the_shader() {
        // Größe wie `Develop` mit skalarer Anordnung
        assert_eq!(size_of::<DevelopGpu>(), 320);
    }
}
