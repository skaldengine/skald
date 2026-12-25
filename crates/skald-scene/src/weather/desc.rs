use super::states::{Outlook, PRESETS};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SkyDesc {
    pub time: f32,
    pub day: f32,
    pub latitude: f32,
    pub north: f32,
    pub speed: f32,
    pub moon_phase: Option<f32>,
    pub haze: f32,
    pub ozone: f32,
    pub stars: f32,
    pub sun: f32,
    pub moon: f32,
    pub sun_size: f32,
    pub moon_size: f32,
    pub altitude: f32,
    pub adapt: f32,
}
impl Default for SkyDesc {
    fn default() -> Self {
        Self {
            time: 10.0,
            day: 172.0,
            latitude: 47.0,
            north: 270.0,
            speed: 0.0,
            moon_phase: None,
            haze: 1.0,
            ozone: 1.0,
            stars: 1.0,
            sun: 1.0,
            moon: 1.0,
            sun_size: 0.6,
            moon_size: 1.1,
            altitude: 600.0,
            adapt: 1.0,
        }
    }
}
impl SkyDesc {
    pub fn advance(&mut self, dt: f32) {
        self.time += dt * self.speed / 60.0;
        let days = (self.time / 24.0).floor();
        self.time -= days * 24.0;
        self.day = (self.day + days - 1.0).rem_euclid(365.0) + 1.0;
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WeatherDesc {
    pub state: String,
    pub states: BTreeMap<String, OwnDesc>,
    pub cloud_base: f32,
    pub cloud_top: f32,
    pub wind_angle: f32,
    pub bank_level: f32,
    pub bank_height: f32,
    pub morning_mist: f32,
    pub wet: f32,
    pub puddles: f32,
    pub snow_depth: f32,
    pub pace: f32,
    pub melt: f32,
    pub snow_line: Option<f32>,
    pub autumn: Option<f32>,
    pub sand_color: [f32; 3],
    pub lens: f32,
    pub rainbow: f32,
    pub sounds: SoundsDesc,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SoundsDesc {
    pub rain: String,
    pub hail: String,
    pub wind: String,
    pub thunder: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OwnDesc {
    pub base: String,
    #[serde(flatten)]
    pub change: BTreeMap<String, f32>,
}
impl Default for WeatherDesc {
    fn default() -> Self {
        Self {
            state: "fair".into(),
            states: BTreeMap::new(),
            cloud_base: 900.0,
            cloud_top: 3000.0,
            wind_angle: 24.0,
            bank_level: 0.0,
            bank_height: 30.0,
            morning_mist: 0.0,
            wet: 0.0,
            puddles: 0.0,
            snow_depth: 0.0,
            pace: 1.0,
            melt: 1.0,
            snow_line: None,
            autumn: None,
            sand_color: [0.86, 0.62, 0.38],
            lens: 0.6,
            rainbow: 1.0,
            sounds: SoundsDesc::default(),
        }
    }
}
impl WeatherDesc {
    pub fn top(&self) -> f32 {
        self.cloud_top.max(self.cloud_base + 100.0)
    }
    pub fn below(&self, y: f32) -> f32 {
        1.0 - ((y - self.cloud_base) / (self.top() - self.cloud_base) * 2.0).clamp(0.0, 1.0)
    }
    pub fn find(&self, name: &str) -> Result<Outlook> {
        let own = self.states.get(name);
        let base = own.map_or(name, |o| if o.base.is_empty() { "clear" } else { &o.base });
        let preset = PRESETS.iter().find(|p| p.0 == base).with_context(|| {
            let all: Vec<&str> = self.states.keys().map(String::as_str).chain(PRESETS.map(|p| p.0)).collect();
            format!("weather: there is no state '{base}'. Available: {}", all.join(", "))
        })?;
        let Some(o) = own else { return Ok(preset.1) };
        let mut j = serde_json::to_value(preset.1)?;
        let m = j.as_object_mut().unwrap();
        m.extend(o.change.iter().map(|(k, v)| (k.clone(), (*v).into())));
        serde_json::from_value(j).with_context(|| format!("weather.states.{name}"))
    }
    pub fn check(&self) -> Result<()> {
        self.states.keys().chain([&self.state]).try_for_each(|n| self.find(n).map(|_| ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn own_states_build_on_a_preset() {
        let t = "state = 'gale'\n[states.gale]\nbase = 'storm'\nwind = 20.0";
        let d: WeatherDesc = toml::from_str(t).unwrap();
        let l = d.find("gale").unwrap();
        assert_eq!((l.wind, l.rain), (20.0, 1.0));
        let bad: WeatherDesc = toml::from_str("[states.x]\nwnd = 1.0").unwrap();
        assert!(bad.check().is_err());
        assert!(d.find("nice").unwrap_err().to_string().contains("gale, clear"));
    }
    #[test]
    fn midnight_starts_the_next_day() {
        let mut s = SkyDesc { time: 23.9, day: 365.0, speed: 60.0, ..Default::default() };
        s.advance(0.5);
        assert!((s.time - 0.4).abs() < 1e-3 && s.day == 1.0, "{} {}", s.time, s.day);
    }
}
