//! `cars/<name>.toml`, `tyres/<name>.toml`, `surfaces.toml` und `tracks/<name>.toml` lesen.
use crate::assets::{Assets, TRACK};
use crate::scene::SceneDesc;
use anyhow::{Context, Result, bail};
use skald_drive::{
    CarDesc, Surfaces,
    desc::{PRESETS, TyreDesc},
    track::{Line, Road, TrackDesc, line},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

/// Bauplan eines Autos
#[derive(Debug, Clone)]
pub struct Make {
    pub name: String,
    pub desc: Arc<CarDesc>,
    pub tyres: [TyreDesc; 2],
}
impl Make {
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let d = &self.desc;
        let own = [&d.model, &d.front.wheel, &d.front.caliper, &d.rear.wheel, &d.rear.caliper];
        own.into_iter()
            .chain(super::cabin::Cabin::models(d))
            .chain(d.part.iter().map(|p| &p.model))
            .filter(|m| !m.is_empty())
    }
}
/// `assist` einer Szene
#[derive(Clone, Copy, Debug, Default, serde::Deserialize, serde::Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Assist {
    Simulation,
    #[default]
    Sport,
    Arcade,
}
impl Assist {
    pub fn help(self) -> f32 {
        match self {
            Self::Simulation => 0.0,
            Self::Sport => 0.5,
            Self::Arcade => 1.0,
        }
    }
}
pub struct Track {
    pub name: String,
    pub road: Road,
    lines: Mutex<BTreeMap<u32, Arc<Line>>>,
}
impl Track {
    pub fn new(name: &str, road: Road) -> Self {
        Self { name: name.into(), road, lines: Default::default() }
    }
    /// Ideallinie für ein Auto dieser Breite
    pub fn line(&self, width: f32) -> Arc<Line> {
        let key = (width * 5.0).round() as u32;
        // Nicht unter dem Schloss rechnen
        if let Some(l) = self.lines.lock().unwrap().get(&key) {
            return l.clone();
        }
        let l = Arc::new(line::best(&self.road, key as f32 * 0.1 + 0.35));
        self.lines.lock().unwrap().insert(key, l.clone());
        l
    }
}
/// Name des Modells einer Strecke
pub fn model_of(track: &str) -> String {
    format!("{TRACK}{track}")
}

impl SceneDesc {
    /// Baupläne aller Autos dieser Szene lesen
    pub(crate) fn gather_cars(&mut self, a: &Assets) -> Result<()> {
        let mut names: BTreeSet<String> = self.descs().filter_map(|e| e.car.clone()).collect();
        // Vorgemerkte, die nur das Skript hinstellt
        let early = self.preload.iter().chain(&a.info.preload);
        names.extend(early.filter(|n| !a.cook.has_mesh(n) && a.has_car(n)).cloned());
        for n in names {
            self.fleet.insert(n.clone(), Arc::new(a.car(&n)?));
        }
        Ok(())
    }
}
impl Assets {
    pub fn surfaces_of_cars(&self) -> Result<Surfaces> {
        Surfaces::parse(&if self.has("surfaces.toml") { self.text("surfaces.toml")? } else { String::new() })
    }
    /// Gibt es dieses Auto?
    pub fn has_car(&self, name: &str) -> bool {
        self.has(&format!("cars/{name}.toml")) || PRESETS.iter().any(|p| p.0 == name)
    }
    /// Auto aus einer Datei. Eine Vorlage geht auch ohne Datei
    pub fn car(&self, name: &str) -> Result<Make> {
        let file = format!("cars/{name}.toml");
        let text = if self.has(&file) {
            self.text(&file)?
        } else if PRESETS.iter().any(|p| p.0 == name) {
            format!("preset = '{name}'")
        } else {
            let have = self.list("cars", "toml");
            bail!("{file} is missing. Available: {have:?} and the presets {:?}", PRESETS.map(|p| p.0));
        };
        let tyres = |n: &str| -> Option<toml::Table> { self.text(&format!("tyres/{n}.toml")).ok()?.parse().ok() };
        let (desc, tyres) = CarDesc::parse(&text, &tyres).with_context(|| file)?;
        Ok(Make { name: name.into(), desc: Arc::new(desc), tyres })
    }
    pub fn track_desc(&self, name: &str) -> Result<TrackDesc> {
        let file = format!("tracks/{name}.toml");
        TrackDesc::parse(
            &self.text(&file).with_context(|| {
                format!("track '{name}' does not exist. Available: {:?}", self.list("tracks", "toml"))
            })?,
        )
        .with_context(|| file)
    }
    pub fn track(&self, name: &str) -> Result<Track> {
        let (d, all) = (self.track_desc(name)?, self.surfaces_of_cars()?);
        let (road, _) = self.cook.road(&d, &all).with_context(|| format!("tracks/{name}.toml"))?;
        Ok(Track::new(name, road))
    }
}
