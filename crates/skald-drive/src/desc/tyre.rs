//! Reifen: eingebaute Mischungen und eigene, die sich auf sie berufen.
use super::{finite, preset::merge};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

const TEXT: &str = include_str!("../../presets/tyres.toml");
pub const TYRES: [&str; 12] =
    ["road", "sport", "semi", "slick", "rain", "gravel", "offroad", "kart", "truck", "bike", "bicycle", "belt"];

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TyreDesc {
    pub grip: f32,
    /// Bester Winkel in Grad, bester Schlupf
    pub peak: [f32; 2],
    pub slide: f32,
    pub stiff: f32,
    pub load: f32,
    /// Beste Temperatur und wie weit sie abweichen darf, °C
    pub heat: [f32; 2],
    pub wear: f32,
    pub wet: f32,
    pub loose: f32,
    pub spring: f32,
    /// Rollwiderstand als Anteil der Last
    pub roll: f32,
    /// Wie rund der Querschnitt ist: 0 = flach wie am Auto, 1 = wie am Motorrad, das sich hineinlegt
    #[serde(default)]
    pub round: f32,
}
impl TyreDesc {
    /// `own` kennt die Reifen des Autos und des Spiels
    pub fn find(name: &str, own: &dyn Fn(&str) -> Option<toml::Table>) -> Result<Self> {
        let t = Self::table(name, own, 0)?;
        finite(&t).with_context(|| format!("tyre '{name}'"))?;
        let d: Self = toml::Value::Table(t).try_into()?;
        d.check(name)?;
        Ok(d)
    }
    fn check(&self, n: &str) -> Result<()> {
        ensure!(self.grip > 0.0 && self.stiff > 0.0, "tyre '{n}': grip and stiff have to be above 0");
        ensure!(
            self.peak[0] > 0.0 && self.peak[0] < 60.0 && self.peak[1] > 0.0,
            "tyre '{n}': peak is [degrees, slip], both above 0, the first below 60"
        );
        ensure!(self.spring > 0.5, "tyre '{n}': spring is in N/mm and has to be above 0.5");
        ensure!(self.wear >= 0.0 && self.roll >= 0.0, "tyre '{n}': wear and roll have to be 0 or above");
        Ok(())
    }
    fn table(name: &str, own: &dyn Fn(&str) -> Option<toml::Table>, deep: u32) -> Result<toml::Table> {
        if deep > 8 {
            bail!("tyre '{name}': `like` goes round in circles");
        }
        if let Some(mut t) = own(name) {
            let like = t.remove("like");
            let like = like.as_ref().map(|l| l.as_str().context("like has to be a text")).transpose()?;
            // Wer einen eingebauten Reifen nur ändert, meint mit demselben Namen den eingebauten
            let like = like.unwrap_or("road");
            let next: &dyn Fn(&str) -> Option<toml::Table> = if like == name { &|_| None } else { own };
            let mut base = Self::table(like, next, deep + 1)?;
            merge(&mut base, t);
            return Ok(base);
        }
        let mut all: toml::Table = TEXT.parse()?;
        match all.remove(name) {
            Some(toml::Value::Table(t)) => Ok(t),
            _ => bail!("tyre '{name}' does not exist. Built in: {}", TYRES.join(", ")),
        }
    }
}
