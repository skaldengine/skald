mod astro;
mod cloud;
mod dawn;
mod day;
mod front;
mod ground;
mod light;
mod soil;
mod sound;
mod storm;
mod view;
mod views;
mod wind;

pub(crate) use day::Day;
pub use skald_scene::weather::{Outlook, OwnDesc, PRESETS, SkyDesc, SoundsDesc, WeatherDesc};

use crate::{
    assets::Height,
    scene::{Rng, SceneDesc},
    world::{MOST, World},
};
use anyhow::{Context, Result};
use front::Clouds;
use glam::{Vec2, Vec3};
use skald_render::Soil;
use std::sync::Arc;
use storm::Storm;

#[derive(Clone, Default)]
pub struct Weather {
    from: Outlook,
    to: Outlook,
    clouds: Clouds,
    pub name: String,
    pub wish: Option<String>,
    pub mix: f32,
    seconds: f32,
    pub now: Outlook,
    pub wind: Vec2,
    gust: f32,
    dir: Vec2,
    drift: Vec2,
    cloud_drift: Vec2,
    cloud_move: Vec2,
    rain_path: Vec3,
    snow_path: Vec3,
    pub wet: f32,
    pub puddles: f32,
    pub snow_depth: f32,
    drip: f32,
    melt: f32,
    veil: f32,
    lens: [f32; MOST],
    above: [f32; MOST],
    pub open: f32,
    storm: Storm,
    rng: Rng,
    origin: Vec2,
    soil: Option<Arc<Soil>>,
    tick: u32,
    views: Vec<Weather>,
}

impl Weather {
    pub fn new(s: &SceneDesc, h: Option<&Height>, seed: u64) -> Result<Self> {
        let Some(d) = &s.weather else { return Ok(Self { open: 1.0, ..Self::default() }) };
        let first = d.find(&d.state)?;
        let dir = Vec2::from_angle(d.wind_angle.to_radians());
        let mut w = Self {
            from: first,
            to: first,
            clouds: Clouds::new(&first),
            now: first,
            name: d.state.clone(),
            mix: 1.0,
            dir,
            wind: dir * first.wind,
            wet: d.wet.max(if first.rain > 0.1 { 1.0 } else { 0.0 }),
            puddles: d.puddles,
            snow_depth: d.snow_depth,
            above: [1.0; MOST],
            open: 1.0,
            rng: Rng(seed ^ 0x57ea_7e12),
            soil: h.map(|h| Arc::new(soil::soil(h))),
            ..Self::default()
        };
        w.storm.plan(&mut w.rng);
        Ok(w)
    }
    pub fn change(&mut self, name: &str, to: Outlook, seconds: f32) {
        self.clouds.turn(&self.to, &to, self.mix);
        (self.from, self.to) = (self.now, to);
        self.name = name.into();
        self.seconds = seconds;
        self.mix = 0.0;
        if seconds <= 0.0 {
            (self.from, self.now, self.mix) = (to, to, 1.0);
            self.clouds = Clouds::new(&to);
        }
    }
    pub fn take_over(&mut self, old: &Weather, shift: Vec3) {
        let soil = self.soil.take();
        let (name, to) = (std::mem::take(&mut self.name), self.to);
        *self = Weather { soil, wish: None, ..old.clone() };
        self.origin += Vec2::new(shift.x, shift.z);
        self.storm.shift(shift);
        self.views.iter_mut().for_each(|v| v.origin += Vec2::new(shift.x, shift.z));
        if name.is_empty() {
            return;
        }
        self.views.iter_mut().filter(|v| v.name != name).for_each(|v| v.change(&name, to, 20.0));
        if name != self.name {
            self.change(&name, to, 20.0);
        }
    }
    pub fn is_dry(&self) -> bool {
        let falls = |o: &Outlook| o.rain + o.snow + o.hail;
        let ground = self.wet + self.puddles + self.snow_depth + self.drip;
        self.wish.is_none() && ground == 0.0 && [&self.from, &self.to, &self.now].into_iter().all(|o| falls(o) == 0.0)
    }
    pub fn has_snow(&self) -> bool {
        self.snow_depth > 0.0 || [&self.from, &self.to, &self.now].into_iter().any(|o| o.snow > 0.0)
    }
    pub fn go_on(&mut self, old: &Weather) {
        self.drift = old.drift;
    }
    fn step_mix(&mut self, dt: f32) {
        if self.mix < 1.0 {
            self.mix = (self.mix + dt / self.seconds.max(1e-3)).min(1.0);
        }
        if self.mix >= 1.0 {
            self.from = self.to;
            self.clouds = Clouds::new(&self.to);
        }
        self.now = self.from.toward(&self.to, self.mix);
    }
}

impl World {
    pub(crate) fn weather_step(&mut self) {
        let dt = self.dt;
        if let Some(s) = &mut self.scene.sky {
            s.advance(dt);
        }
        self.waft(dt);
        let Some(d) = self.scene.weather.clone() else { return };
        let mut w = std::mem::take(&mut self.weather);
        w.tick = w.tick.wrapping_add(1);
        w.step_mix(dt);
        w.blow(self, dt);
        w.settle(self, &d, dt);
        w.step_views(self, &d, dt);
        w.shelter(self, &d, dt);
        w.thunder(self, &d, dt);
        w.sounds(self, &d);
        self.weather = w;
    }
    pub(crate) fn waft(&mut self, dt: f32) {
        if self.scene.weather.is_none() {
            let v = self.wind();
            self.weather.drift += Vec2::new(v.x, v.z * 0.914) * dt;
        }
    }
    pub fn wind(&self) -> Vec3 {
        if self.scene.weather.is_some() {
            Vec3::new(self.weather.wind.x, 0.0, self.weather.wind.y)
        } else {
            Vec3::new(1.6, 0.0, 0.7) * self.scene.env.wind
        }
    }
    pub(crate) fn steady_wind(&self) -> Vec2 {
        let blow = self.scene.env.wind;
        if self.scene.weather.is_some() {
            self.weather.dir * self.weather.now.wind * blow
        } else {
            Vec2::new(1.6, 0.7) * blow
        }
    }
    pub fn set_weather(&mut self, name: &str, seconds: f32) -> Result<()> {
        let to = self.weather_desc()?.find(name)?;
        self.weather.change_all(name, to, seconds);
        self.weather.wish = Some(name.into());
        Ok(())
    }
    pub(crate) fn plain_weather(&self) -> Option<String> {
        let d = self.scene.weather.as_ref()?;
        Some(self.weather.wish.clone().unwrap_or_else(|| d.state.clone()))
    }
    pub(crate) fn weather_desc(&self) -> Result<&WeatherDesc> {
        self.scene.weather.as_ref().context("this scene has no [weather] table")
    }
    pub fn sun(&self) -> Result<Vec3> {
        Ok(astro::bodies(self.scene.sky.as_ref().context("this scene has no [sky] table")?).sun)
    }
    pub fn strike(&mut self, at: Vec3) -> Result<()> {
        let d = self.weather_desc()?.clone();
        let mut w = std::mem::take(&mut self.weather);
        w.strike(self, &d, at, true);
        self.weather = w;
        Ok(())
    }
}
