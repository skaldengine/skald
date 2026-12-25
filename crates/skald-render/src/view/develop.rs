use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub id: u32,
    pub foot: Vec3,
    pub head: Vec3,
    pub radius: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Meter {
    pub strength: f32,
    pub min: f32,
    pub max: f32,
    pub indoor: f32,
    pub to_light: f32,
    pub to_dark: f32,
    pub skip: [f32; 2],
    pub zones: [f32; 9],
}
impl Default for Meter {
    fn default() -> Self {
        Self {
            strength: 0.55,
            min: 0.72,
            max: 1.62,
            indoor: 8.0,
            to_light: 3.2,
            to_dark: 1.3,
            skip: [0.05, 0.03],
            zones: [0.55, 0.75, 0.55, 0.75, 1.0, 0.75, 0.55, 0.75, 0.55],
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Regions {
    pub highlights: f32,
    pub shadows: f32,
    pub detail: f32,
}
impl Default for Regions {
    fn default() -> Self {
        Self { highlights: 0.6, shadows: 0.6, detail: 1.0 }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Tone {
    pub color: [f32; 3],
    pub stops: f32,
    pub saturation: f32,
}
impl Default for Tone {
    fn default() -> Self {
        Self { color: [1.0; 3], stops: 0.0, saturation: 1.0 }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Grade {
    pub temperature: f32,
    pub tint: f32,
    pub shadows: Tone,
    pub mids: Tone,
    pub highlights: Tone,
    pub split: [f32; 2],
    pub vibrance: f32,
    pub curve: Vec<[f32; 2]>,
    pub red: Vec<[f32; 2]>,
    pub green: Vec<[f32; 2]>,
    pub blue: Vec<[f32; 2]>,
    pub lut: String,
    pub lut_strength: f32,
    #[serde(skip)]
    pub next: Option<(String, f32)>,
}
impl Default for Grade {
    fn default() -> Self {
        Self {
            temperature: 6500.0,
            tint: 0.0,
            shadows: Tone::default(),
            mids: Tone::default(),
            highlights: Tone::default(),
            split: [-2.5, 1.5],
            vibrance: 0.0,
            curve: vec![],
            red: vec![],
            green: vec![],
            blue: vec![],
            lut: String::new(),
            lut_strength: 1.0,
            next: None,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Glare {
    pub bloom: f32,
    pub spread: f32,
    pub dirt: f32,
    pub flares: f32,
    pub streak: f32,
    pub streak_color: [f32; 3],
}
impl Default for Glare {
    fn default() -> Self {
        Self { bloom: 0.075, spread: 0.62, dirt: 0.0, flares: 0.0, streak: 0.0, streak_color: [0.45, 0.65, 1.0] }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Lens {
    pub blades: u32,
    pub turn: f32,
    pub cats_eye: f32,
    pub squeeze: f32,
    pub blur: f32,
    pub fstop: f32,
}
impl Default for Lens {
    fn default() -> Self {
        Self { blades: 0, turn: 0.0, cats_eye: 0.35, squeeze: 1.0, blur: 0.018, fstop: 0.0 }
    }
}
impl Lens {
    pub fn blur(&self, aperture: f32, fov: f32, focus: f32) -> [f32; 2] {
        let most = self.blur.clamp(0.0, 0.05);
        if self.fstop <= 0.0 {
            return [aperture.max(0.0) * most, most * (aperture * 2.0).clamp(0.0, 1.0)];
        }
        const HIGH: f32 = 0.024;
        let f = HIGH * 0.5 / (fov.to_radians() * 0.5).tan();
        [f * f / (2.0 * self.fstop * (focus - f).max(0.05)) / HIGH, 0.05]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_portrait_lens_blurs_the_distance() {
        let l = Lens { fstop: 1.8, ..Default::default() };
        let r = l.blur(0.0, 16.07, 2.0)[0];
        assert!((r - 0.0437).abs() < 0.002, "{r}");
        assert_eq!(Lens::default().blur(0.0, 50.0, 4.0), [0.0, 0.0]);
    }
}
