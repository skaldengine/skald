use crate::SceneDesc;
use anyhow::{Context, Result, bail, ensure};
use skald_drive::{
    CarDesc,
    desc::{PRESETS, Tune, TyreDesc},
};
use skald_ui::Folder;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub const TRACK: &str = "track_";

#[derive(Debug, Clone)]
pub struct Make {
    pub name: String,
    pub desc: Arc<CarDesc>,
    pub tyres: [TyreDesc; 2],
    shelf: BTreeMap<String, toml::Table>,
}
impl Make {
    pub fn read(a: &Folder, name: &str) -> Result<Self> {
        ensure!(!cfg!(feature = "flat"), "the car '{name}' is 3D, and this program plays 2D scenes only");
        let file = format!("cars/{name}.toml");
        a.switched_on("cars", &format!("The car '{name}'"))?;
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
    pub fn tyre(&self, name: &str) -> Result<TyreDesc> {
        TyreDesc::find(name, &|n| self.desc.tyre.get(n).or_else(|| self.shelf.get(n)).cloned())
    }
    pub fn tuned(&self, all: &[Tune]) -> Result<Self> {
        let (desc, tyres) = self.desc.tuned(all, &|n| self.shelf.get(n).cloned())?;
        Ok(Self { name: self.name.clone(), desc: Arc::new(desc), tyres, shelf: self.shelf.clone() })
    }
    pub fn exists(a: &Folder, name: &str) -> bool {
        PRESETS.iter().any(|p| p.0 == name) || a.has(&format!("cars/{name}.toml"))
    }
    pub fn cabin(d: &CarDesc) -> [&String; 7] {
        let (c, l) = (&d.cabin, &d.lamps);
        [&c.wheel, &c.driver, &c.glass, &c.crank, &l.brake, &l.front, &l.reverse]
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let d = &self.desc;
        let ends = [&d.front, &d.rear].into_iter();
        let own = ends.flat_map(|a| [&a.wheel, &a.wheel_left, &a.caliper, &a.caliper_left]).chain([&d.model]);
        let more = d.part.iter().map(|p| &p.model).chain(d.wiper.iter().map(|w| &w.model));
        let belts = d.belts.iter().flat_map(|b| [&b.roller, &b.link, &b.front.model, &b.rear.model]);
        let all = own.chain(Self::cabin(d)).chain(more).chain(belts);
        all.filter(|m| !m.is_empty())
    }
}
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
pub fn model_of(track: &str) -> String {
    format!("{TRACK}{track}")
}

impl SceneDesc {
    pub(crate) fn gather_cars(&mut self, a: &Folder) -> Result<()> {
        let mut names: BTreeSet<String> = self.descs().filter_map(|e| e.car.clone()).collect();
        names.extend(self.traffic.iter().flat_map(|t| &t.car).map(|c| c.car.clone()));
        let early = self.preload.iter().chain(&a.info.preload);
        let model = |n: &str| ["skraw", "glb"].iter().any(|x| a.has(&format!("models/{n}.{x}")));
        names.extend(early.filter(|n| Make::exists(a, n) && (a.has(&format!("cars/{n}.toml")) || !model(n))).cloned());
        for n in names {
            self.fleet.insert(n.clone(), Arc::new(Make::read(a, &n)?));
        }
        let file =
            self.track.as_ref().and_then(|t| a.text(&format!("tracks/{t}.toml")).ok()?.parse::<toml::Table>().ok());
        if file.is_some_and(|t| t.contains_key("land")) {
            self.road.clear();
        }
        Ok(())
    }
}
