//! `cars/<name>.toml`: ein Auto in den Einheiten eines Datenblatts. Was fehlt, kommt aus einer Vorlage.
mod axle;
mod cabin;
mod drive;
mod engine;
mod lean;
mod preset;
mod tyre;

pub use axle::{AxleDesc, SteerDesc};
pub use cabin::{CabinDesc, LampDesc, WiperDesc};
pub use drive::{AeroDesc, BrakeDesc, DriveDesc, Layout, LockDesc};
pub use engine::{EngineDesc, GearDesc, SOUNDS, Shift, TurboDesc};
pub use lean::LeanDesc;
pub use preset::{PRESETS, merge, table};
pub use tyre::{TYRES, TyreDesc};

use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ein Teil der Karosserie, das bei einem Aufprall abgehen kann
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    pub name: String,
    pub model: String,
    pub at: Vec3,
    pub side: Side,
    /// Ab diesem Tempo des Aufpralls (m/s) reißt es ab
    pub holds: f32,
    pub mass: f32,
    /// Halbe Kanten des Festkörpers, sobald es lose ist, und seine Mitte
    pub half: Vec3,
    pub middle: Vec3,
}
impl Default for PartDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            at: Vec3::ZERO,
            side: Side::Front,
            holds: 6.0,
            mass: 6.0,
            half: Vec3::new(0.4, 0.1, 0.2),
            middle: Vec3::ZERO,
        }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Front,
    Rear,
    Left,
    Right,
    Top,
}
impl Side {
    /// Von welcher Seite kam ein Stoß an der Stelle `p`, in den Achsen des Autos? `half`: halbe Maße
    pub fn of(p: Vec3, half: Vec3) -> Self {
        let q = p / half.max(Vec3::splat(0.1));
        let a = q.abs();
        if a.y > a.x.max(a.z) && q.y > 0.0 {
            Self::Top
        } else if a.z > a.x {
            if q.z < 0.0 { Self::Front } else { Self::Rear }
        } else if q.x < 0.0 {
            Self::Left
        } else {
            Self::Right
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CarDesc {
    /// Vorlage, schon eingerechnet
    #[serde(default)]
    pub preset: String,
    #[serde(default)]
    pub title: String,
    pub mass: f32,
    pub balance: f32,
    pub centre: f32,
    pub size: [f32; 3],
    pub clearance: f32,
    pub wheelbase: f32,
    /// Liter Benzin, 0 = geht nie aus
    #[serde(default)]
    pub tank: f32,
    #[serde(default)]
    pub inertia: Option<Vec3>,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub paint: BTreeMap<String, String>,
    #[serde(default)]
    pub eyes: Option<Vec3>,
    /// Nur für Motorräder und Roller
    #[serde(default)]
    pub lean: Option<LeanDesc>,
    pub front: AxleDesc,
    pub rear: AxleDesc,
    pub steering: SteerDesc,
    pub engine: EngineDesc,
    pub gearbox: GearDesc,
    pub drive: DriveDesc,
    pub brakes: BrakeDesc,
    pub aero: AeroDesc,
    #[serde(default)]
    pub cabin: CabinDesc,
    #[serde(default)]
    pub lamps: LampDesc,
    #[serde(default)]
    pub part: Vec<PartDesc>,
    #[serde(default)]
    pub wiper: Vec<WiperDesc>,
    #[serde(default)]
    pub tyre: BTreeMap<String, toml::Table>,
}

impl CarDesc {
    /// Augen des Fahrers im Auto
    pub fn eyes(&self) -> Vec3 {
        self.eyes.unwrap_or(Vec3::new(-self.size[1] * 0.19, self.size[2] * 0.84, self.wheelbase * 0.07))
    }

    /// Aus dem Text einer Datei. `tyres` liefert Reifen des Spiels nach Namen
    pub fn parse(text: &str, tyres: &dyn Fn(&str) -> Option<toml::Table>) -> Result<(Self, [TyreDesc; 2])> {
        let own: toml::Table = text.parse()?;
        let base = own.get("preset").map(|p| p.as_str().context("preset has to be a text")).transpose()?;
        let mut all = preset::table(base.unwrap_or("hatchback"))?;
        preset::merge(&mut all, own);
        // Über Text gehen die Zeilen in Meldungen verloren, der Schlüssel steht aber darin
        let d: Self = toml::Value::Table(all).try_into()?;
        d.check()?;
        let get = |n: &str| d.tyre.get(n).cloned().or_else(|| tyres(n));
        let t = [&d.front, &d.rear].map(|a| TyreDesc::find(&a.tyre, &get));
        let [a, b] = t;
        let pair = [a.context("front.tyre")?, b.context("rear.tyre")?];
        Ok((d, pair))
    }
    pub fn preset(name: &str) -> Result<(Self, [TyreDesc; 2])> {
        Self::parse(&format!("preset = '{name}'"), &|_| None)
    }
    fn check(&self) -> Result<()> {
        ensure!(self.mass > 20.0, "mass is in kg and has to be above 20");
        ensure!((0.1..=0.9).contains(&self.balance), "balance is the share of the front axle, 0.1 to 0.9");
        ensure!((0.0..=1000.0).contains(&self.tank), "tank is in litres, 0 = never empty");
        ensure!(self.wheelbase > 0.4, "wheelbase is in metres and has to be above 0.4");
        ensure!(self.size.iter().all(|s| *s > 0.2), "size has to be length, width and height in metres");
        ensure!(self.centre > 0.0 && self.centre < self.size[2], "centre has to be between the ground and the roof");
        self.lean.map_or(Ok(()), |l| l.check())?;
        self.front.check("front")?;
        self.rear.check("rear")?;
        self.engine.check()?;
        self.gearbox.check()?;
        ensure!(
            self.part.iter().all(|p| !p.model.is_empty() && !p.name.is_empty()),
            "every [[part]] needs name and model"
        );
        self.wiper.iter().try_for_each(|w| w.check(&self.cabin.glass))?;
        Ok(())
    }
    pub fn axle(&self, wheel: usize) -> &AxleDesc {
        if wheel < 2 { &self.front } else { &self.rear }
    }
    /// Schwerpunkt vom Ursprung aus: Er liegt am Boden, mittig zwischen den Achsen
    pub fn middle(&self) -> Vec3 {
        Vec3::new(0.0, self.centre, self.wheelbase * (0.5 - self.balance))
    }
    /// Mitte des Rads im Stand, vom Ursprung aus. 0 vorn links, 1 vorn rechts, 2 hinten links, 3 hinten rechts
    pub fn hub(&self, wheel: usize) -> Vec3 {
        let a = self.axle(wheel);
        let side = if wheel.is_multiple_of(2) { -0.5 } else { 0.5 };
        let end = if wheel < 2 { -0.5 } else { 0.5 };
        Vec3::new(side * a.track, a.radius, end * self.wheelbase)
    }
    /// Trägheit um x, y, z
    pub fn turning(&self) -> Vec3 {
        self.inertia.unwrap_or_else(|| {
            let [l, b, h] = self.size;
            // Ein voller Quader wäre zu träge um die Längsachse: Blech außen, aber Motor und Fahrer innen
            let m = self.mass / 12.0;
            Vec3::new(m * (l * l * 0.86 + h * h), m * (l * l * 0.92 + b * b), m * (b * b * 1.05 + h * h * 0.9))
        })
    }
    /// So breit ist der Streifen, den es auf der Straße braucht. Ein Motorrad in Schräglage hält Abstand von Kerbs
    pub fn lane(&self) -> f32 {
        self.size[1] + if self.lean.is_some() { 1.0 } else { 0.0 }
    }
    pub fn half(&self) -> Vec3 {
        Vec3::new(self.size[1], self.size[2] - self.clearance, self.size[0]) * 0.5
    }
}
