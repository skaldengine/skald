use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct KeyLightDesc {
    pub key: Option<f32>,
    pub rim: Option<f32>,
    pub fill: Option<f32>,
    pub key_color: Option<[f32; 3]>,
    pub rim_color: Option<[f32; 3]>,
    pub fill_color: Option<[f32; 3]>,
    pub contrast: Option<f32>,
    pub adapt: Option<f32>,
    pub floor: Option<f32>,
    pub far: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyLight {
    pub key: f32,
    pub rim: f32,
    pub fill: f32,
    pub key_color: Option<[f32; 3]>,
    pub rim_color: Option<[f32; 3]>,
    pub fill_color: Option<[f32; 3]>,
    pub contrast: f32,
    pub adapt: f32,
    pub floor: f32,
    pub far: f32,
}
impl KeyLight {
    pub fn new(figure: &KeyLightDesc, scene: &KeyLightDesc) -> Self {
        let (f, s) = (figure, scene);
        Self {
            key: s.key.or(f.key).unwrap_or(0.35),
            rim: s.rim.or(f.rim).unwrap_or(0.9),
            fill: s.fill.or(f.fill).unwrap_or(0.12),
            key_color: s.key_color.or(f.key_color),
            rim_color: s.rim_color.or(f.rim_color),
            fill_color: s.fill_color.or(f.fill_color),
            contrast: s.contrast.or(f.contrast).unwrap_or(0.9),
            adapt: s.adapt.or(f.adapt).unwrap_or(1.5),
            floor: s.floor.or(f.floor).unwrap_or(0.02),
            far: s.far.or(f.far).unwrap_or(22.0),
        }
    }
}
impl KeyLightDesc {
    pub fn check(&self) -> Result<()> {
        let numbers = [
            ("key", self.key),
            ("rim", self.rim),
            ("fill", self.fill),
            ("contrast", self.contrast),
            ("adapt", self.adapt),
            ("floor", self.floor),
            ("far", self.far),
        ];
        for (name, v) in numbers {
            ensure!(v.is_none_or(|v| v.is_finite() && v >= 0.0), "key_light.{name} cannot be below 0");
        }
        ensure!(self.far != Some(0.0), "key_light.far is a distance in metres and has to be above 0");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_changes_only_what_it_names() {
        let figure = KeyLightDesc { key: Some(0.5), rim: Some(1.2), ..Default::default() };
        let scene = KeyLightDesc { rim: Some(2.0), ..Default::default() };
        let r = KeyLight::new(&figure, &scene);
        assert_eq!((r.key, r.rim, r.fill), (0.5, 2.0, 0.12));
    }
    #[test]
    fn wrong_values_are_refused() {
        let bad = |t: &str| toml::from_str::<KeyLightDesc>(t).map_err(|e| e.to_string()).unwrap().check().unwrap_err();
        assert!(bad("rim = -1").to_string().contains("key_light.rim"));
        assert!(bad("far = 0").to_string().contains("metres"));
        assert!(toml::from_str::<KeyLightDesc>("rimm = 1").is_err());
    }
}
