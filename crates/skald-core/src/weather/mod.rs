//! Himmel und Wetter: Tageszeit, Lagen mit weichen Übergängen, Gewitter, Nässe und Schnee. Eine Szene schaltet mit
//! `[sky]` die berechnete Atmosphäre ein und mit `[weather]` Wolken und Wetter. Ohne beides passiert hier nichts.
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
pub use skald_scene::weather::{Lage, OwnDesc, PRESETS, SkyDesc, SoundsDesc, WeatherDesc};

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

/// Zustand zwischen zwei Bildern
#[derive(Clone, Default)]
pub struct Weather {
    /// Wetter vor und hinter der Front
    from: Lage,
    to: Lage,
    /// Dasselbe für die Wolken am ganzen Himmel
    clouds: Clouds,
    pub name: String,
    /// Was ein Skript zuletzt für die ganze Szene gewählt hat, sonst gilt `state`. Kehrt nach einer Gegend zurück
    pub wish: Option<String>,
    /// Übergang: Fortschritt 0 bis 1 und seine Dauer in Sekunden
    pub mix: f32,
    seconds: f32,
    /// Was hier und jetzt gilt
    pub now: Lage,
    /// Luft: Geschwindigkeit samt Böen, Richtung ohne sie, zurückgelegte Wege
    pub wind: Vec2,
    gust: f32,
    dir: Vec2,
    drift: Vec2,
    cloud_drift: Vec2,
    cloud_move: Vec2,
    rain_path: Vec3,
    snow_path: Vec3,
    /// Boden: 0 bis 1, Schnee in Metern
    pub wet: f32,
    pub puddles: f32,
    pub snow_depth: f32,
    drip: f32,
    melt: f32,
    /// Regen, der eben noch in der Luft hing, für den Regenbogen
    veil: f32,
    /// Tropfen auf der Linse und freier Himmel darüber, je Kamera eines geteilten Bildschirms
    lens: [f32; MOST],
    above: [f32; MOST],
    /// 1 = über der ersten Kamera ist freier Himmel
    pub open: f32,
    storm: Storm,
    rng: Rng,
    /// Verschiebung durch nahtlose Wechsel, wie im Renderer
    origin: Vec2,
    soil: Option<Arc<Soil>>,
    /// Bilder seit Beginn, für Arbeit, die sich verteilt
    tick: u32,
    /// Wetter der Kameras ab der zweiten, sobald eine davon ein anderes hat, siehe `views.rs`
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
    /// Neues Wetter zieht in `seconds` herauf
    pub fn change(&mut self, name: &str, to: Lage, seconds: f32) {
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
    /// Nach einem nahtlosen Wechsel geht das Wetter weiter, wo es war. Gelände und Lage der neuen Szene bleiben.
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
    /// Nach einem Wechsel zwischen Szenen mit und ohne Wetter ziehen wenigstens die Schwaden weiter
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
    /// Himmel und Wetter ein Bild weiter. Läuft vor der Bewegung, damit der Wind schon stimmt.
    pub(crate) fn weather_step(&mut self) {
        let dt = self.dt;
        if let Some(s) = &mut self.scene.sky {
            s.advance(dt);
        }
        self.waft(dt);
        let Some(d) = self.scene.weather.clone() else { return };
        // Das Wetter braucht die Welt und die Welt das Wetter: so lange liegt es daneben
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
    /// Ohne Wetter treiben Nebel und Staub mit dem Wind aus `[env]`. Aufsummiert, damit nichts springt, wenn er sich
    /// ändert
    pub(crate) fn waft(&mut self, dt: f32) {
        if self.scene.weather.is_none() {
            let v = self.wind();
            self.weather.drift += Vec2::new(v.x, v.z * 0.914) * dt;
        }
    }
    /// Wind in m/s, wie ihn Stoff und Teilchen spüren
    pub fn wind(&self) -> Vec3 {
        if self.scene.weather.is_some() {
            Vec3::new(self.weather.wind.x, 0.0, self.weather.wind.y)
        } else {
            Vec3::new(1.6, 0.0, 0.7) * self.scene.env.wind
        }
    }
    /// Derselbe Wind ohne seine Böen: Er macht die Wellen des Meeres
    pub(crate) fn steady_wind(&self) -> Vec2 {
        let blow = self.scene.env.wind;
        if self.scene.weather.is_some() {
            self.weather.dir * self.weather.now.wind * blow
        } else {
            Vec2::new(1.6, 0.7) * blow
        }
    }
    /// Für alle Kameras, bis eine davon in eine Gegend mit eigenem Wetter kommt
    pub fn set_weather(&mut self, name: &str, seconds: f32) -> Result<()> {
        let to = self.weather_desc()?.find(name)?;
        self.weather.change_all(name, to, seconds);
        self.weather.wish = Some(name.into());
        Ok(())
    }
    /// Lage der Szene dort, wo keine Gegend eine eigene hat
    pub(crate) fn plain_weather(&self) -> Option<String> {
        let d = self.scene.weather.as_ref()?;
        Some(self.weather.wish.clone().unwrap_or_else(|| d.state.clone()))
    }
    pub(crate) fn weather_desc(&self) -> Result<&WeatherDesc> {
        self.scene.weather.as_ref().context("this scene has no [weather] table")
    }
    /// Richtung zur Sonne
    pub fn sun(&self) -> Result<Vec3> {
        Ok(astro::bodies(self.scene.sky.as_ref().context("this scene has no [sky] table")?).sun)
    }
    /// Blitz mit Donner an einer Stelle, die ein Skript bestimmt
    pub fn strike(&mut self, at: Vec3) -> Result<()> {
        let d = self.weather_desc()?.clone();
        let mut w = std::mem::take(&mut self.weather);
        w.strike(self, &d, at, true);
        self.weather = w;
        Ok(())
    }
}
