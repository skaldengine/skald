//! Was in `lands/<name>.toml` und `biomes/<name>.toml` steht.
mod biome;
mod ground;
mod known;
mod layer;
mod place;
pub mod rows;
mod spline;

pub use biome::{BiomeDesc, GrassDesc, PlantDesc};
pub use ground::{BiomeUse, GroundDesc, MOST_GROUNDS, RegionDesc, VolumeDesc, VolumeKind};
pub use layer::{Blend, LayerDesc, LayerKind, Span, Stroke, StrokeMode};
pub use place::Where;
pub use spline::{AlongDesc, KerbDesc, Knot, SplineDesc, SplineKind};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LandDesc {
    pub size: f32,
    pub seed: u32,
    pub base: f32,
    pub grid: Option<f32>,
    pub cell: f32,
    pub sea: Option<f32>,
    /// Schlüssel für das `[[water]]` des Meers. Diese Kiste kennt sie nicht
    pub sea_water: Option<toml::Table>,
    pub horizon: f32,
    pub layer: Vec<LayerDesc>,
    pub spline: Vec<SplineDesc>,
    pub volume: Vec<VolumeDesc>,
    pub ground: Vec<GroundDesc>,
    pub biome: Vec<BiomeUse>,
    pub region: Vec<RegionDesc>,
}
impl Default for LandDesc {
    fn default() -> Self {
        Self {
            size: 2048.0,
            seed: 1,
            base: 0.0,
            grid: None,
            cell: 0.25,
            sea: None,
            sea_water: None,
            horizon: 12000.0,
            layer: vec![],
            spline: vec![],
            volume: vec![],
            ground: vec![],
            biome: vec![],
            region: vec![],
        }
    }
}
impl LandDesc {
    /// Aus der Hauptdatei und den Dateien in ihrem Ordner, je Name und Inhalt. In diesen stehen nur Listen
    pub fn parse(files: &[(String, String)]) -> Result<Self> {
        let mut all: Option<Self> = None;
        for (name, text) in files {
            let part: Self = toml::from_str(text).with_context(|| name.clone())?;
            let Some(a) = &mut all else {
                all = Some(part);
                continue;
            };
            let t: toml::Table = toml::from_str(text)?;
            if let Some(k) = t.iter().find(|(_, v)| !v.is_array()).map(|(k, _)| k) {
                bail!("{name}: '{k}' belongs into {}", files[0].0);
            }
            a.layer.extend(part.layer);
            a.spline.extend(part.spline);
            a.volume.extend(part.volume);
            a.ground.extend(part.ground);
            a.biome.extend(part.biome);
            a.region.extend(part.region);
        }
        let a = all.context("the land has no file")?;
        a.check().with_context(|| files[0].0.clone())?;
        Ok(a)
    }
    pub fn check(&self) -> Result<()> {
        ensure!((64.0..=16384.0).contains(&self.size), "size = {} has to be between 64 and 16384", self.size);
        ensure!((0.1..=4.0).contains(&self.cell), "cell = {} has to be between 0.1 and 4", self.cell);
        ensure!(
            self.grid.is_none_or(|g| g >= 0.5 && self.size / g <= 4096.5),
            "grid is too fine: size / 4096 at least"
        );
        for (i, l) in self.layer.iter().enumerate() {
            l.check().with_context(|| format!("[[layer]] no. {} '{}'", i + 1, l.name))?;
        }
        let mut names = BTreeSet::new();
        let ways = self.spline.iter().map(|s| &s.name).chain(self.layer.iter().map(|l| &l.name));
        for n in ways.filter(|n| !n.is_empty()) {
            ensure!(names.insert(n), "the name '{n}' is used twice");
        }
        for s in &self.spline {
            ensure!(!s.name.is_empty(), "[[spline]] needs a name");
            s.knots()?;
            ensure!(
                !s.find || s.kind != SplineKind::Cable,
                "[[spline]] '{}': a cable hangs straight from point to point, 'find' is for roads and paths",
                s.name
            );
            self.ground_or_none(&s.paint).with_context(|| format!("[[spline]] '{}', paint", s.name))?;
        }
        for v in &self.volume {
            v.points()?;
            self.ground_or_none(&v.ground).with_context(|| format!("[[volume]] '{}'", v.name))?;
        }
        for l in &self.layer {
            self.ground_or_none(&l.ground).with_context(|| format!("[[layer]] '{}'", l.name))?;
        }
        for g in &self.ground {
            self.ground_or_none(&g.under).with_context(|| format!("[[ground]] '{}', under", g.name))?;
            let most = crate::dig::MOST;
            ensure!(
                (0.0..=most).contains(&g.dig),
                "[[ground]] '{}': dig has to be between 0 and {most} metres",
                g.name
            );
        }
        ensure!(
            self.ground.len() <= MOST_GROUNDS,
            "{} grounds, at most {MOST_GROUNDS} are possible",
            self.ground.len()
        );
        Ok(())
    }
    /// Nummer eines Bodens, `None` bei leerem Namen
    pub fn ground_or_none(&self, name: &str) -> Result<Option<usize>> {
        if name.is_empty() {
            return Ok(None);
        }
        let all = || self.ground.iter().map(|g| g.name.as_str()).collect::<Vec<_>>().join(", ");
        let at = self.ground.iter().position(|g| g.name == name);
        Ok(Some(at.with_context(|| format!("ground '{name}' does not exist. There are: {}", all()))?))
    }
    /// Abstand der Punkte, auf denen Regen und Flüsse gerechnet werden
    pub fn grid(&self) -> f32 {
        self.grid.unwrap_or((self.size / 2048.0).max(1.0))
    }
}
