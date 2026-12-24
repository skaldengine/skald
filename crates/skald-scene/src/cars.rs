//! Autos einer Szene: `cars/<name>.toml` und `tyres/<name>.toml` lesen, `assist`, Name des Streckenmodells.
use crate::SceneDesc;
use anyhow::{Context, Result, bail};
use skald_drive::{
    CarDesc,
    desc::{PRESETS, Tune, TyreDesc},
};
use skald_ui::Folder;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// So heißen die Modelle von Strecken
pub const TRACK: &str = "track_";

/// Bauplan eines Autos
#[derive(Debug, Clone)]
pub struct Make {
    pub name: String,
    pub desc: Arc<CarDesc>,
    pub tyres: [TyreDesc; 2],
    /// Reifen des Spiels aus `tyres/`, für den Wechsel an der Box
    shelf: BTreeMap<String, toml::Table>,
}
impl Make {
    /// Auto aus einer Datei. Eine Vorlage geht auch ohne Datei
    pub fn read(a: &Folder, name: &str) -> Result<Self> {
        let file = format!("cars/{name}.toml");
        let text = if a.has(&file) {
            a.text(&file)?
        } else if Self::exists(a, name) {
            format!("preset = '{name}'")
        } else {
            let have = a.list("cars", "toml");
            bail!("{file} is missing. Available: {have:?} and the presets {:?}", PRESETS.map(|p| p.0));
        };
        let mut shelf = BTreeMap::new();
        for n in a.list("tyres", "toml") {
            let own = format!("tyres/{n}.toml");
            shelf.insert(n, a.text(&own)?.parse::<toml::Table>().with_context(|| own)?);
        }
        let (desc, tyres) = CarDesc::parse(&text, &|n| shelf.get(n).cloned()).with_context(|| file)?;
        Ok(Self { name: name.into(), desc: Arc::new(desc), tyres, shelf })
    }
    /// Reifen mit diesem Namen: einer des Autos, des Spiels oder ein eingebauter
    pub fn tyre(&self, name: &str) -> Result<TyreDesc> {
        TyreDesc::find(name, &|n| self.desc.tyre.get(n).or_else(|| self.shelf.get(n)).cloned())
    }
    /// Dasselbe Auto mit Teilen und Abstimmung aus der Werkstatt
    pub fn tuned(&self, all: &[Tune]) -> Result<Self> {
        let (desc, tyres) = self.desc.tuned(all, &|n| self.shelf.get(n).cloned())?;
        Ok(Self { name: self.name.clone(), desc: Arc::new(desc), tyres, shelf: self.shelf.clone() })
    }
    pub fn exists(a: &Folder, name: &str) -> bool {
        PRESETS.iter().any(|p| p.0 == name) || a.has(&format!("cars/{name}.toml"))
    }
    /// Lenkrad, Mensch am Steuer, Scheiben, Kurbel, Bremslicht, Scheinwerfer, Rückfahrlicht
    pub fn cabin(d: &CarDesc) -> [&String; 7] {
        let (c, l) = (&d.cabin, &d.lamps);
        [&c.wheel, &c.driver, &c.glass, &c.crank, &l.brake, &l.front, &l.reverse]
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let d = &self.desc;
        let own = [&d.model, &d.front.wheel, &d.front.caliper, &d.rear.wheel, &d.rear.caliper];
        let more = d.part.iter().map(|p| &p.model).chain(d.wiper.iter().map(|w| &w.model));
        let belts = d.belts.iter().flat_map(|b| [&b.roller, &b.link, &b.front.model, &b.rear.model]);
        let all = own.into_iter().chain(Self::cabin(d)).chain(more).chain(belts);
        all.filter(|m| !m.is_empty())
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
/// Name des Modells einer Strecke
pub fn model_of(track: &str) -> String {
    format!("{TRACK}{track}")
}

impl SceneDesc {
    /// Baupläne aller Autos dieser Szene lesen
    pub(crate) fn gather_cars(&mut self, a: &Folder) -> Result<()> {
        let mut names: BTreeSet<String> = self.descs().filter_map(|e| e.car.clone()).collect();
        names.extend(self.traffic.iter().flat_map(|t| &t.car).map(|c| c.car.clone()));
        // Vorgemerkte, die nur das Skript hinstellt. Ein Modell gleichen Namens geht einer Vorlage vor
        let early = self.preload.iter().chain(&a.info.preload);
        let model = |n: &str| ["skraw", "glb"].iter().any(|x| a.has(&format!("models/{n}.{x}")));
        names.extend(early.filter(|n| Make::exists(a, n) && (a.has(&format!("cars/{n}.toml")) || !model(n))).cloned());
        for n in names {
            self.fleet.insert(n.clone(), Arc::new(Make::read(a, &n)?));
        }
        // Eine Strecke auf der Straße eines Landes hat kein eigenes Modell
        let file =
            self.track.as_ref().and_then(|t| a.text(&format!("tracks/{t}.toml")).ok()?.parse::<toml::Table>().ok());
        if file.is_some_and(|t| t.contains_key("land")) {
            self.road.clear();
        }
        Ok(())
    }
}
