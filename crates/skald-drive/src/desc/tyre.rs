//! Reifen: eingebaute Mischungen und eigene, die sich auf sie berufen.
use super::preset::merge;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const TEXT: &str = include_str!("../../presets/tyres.toml");
pub const TYRES: [&str; 10] = ["road", "sport", "semi", "slick", "rain", "gravel", "offroad", "kart", "truck", "bike"];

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
        Ok(toml::Value::Table(Self::table(name, own, 0)?).try_into()?)
    }
    fn table(name: &str, own: &dyn Fn(&str) -> Option<toml::Table>, deep: u32) -> Result<toml::Table> {
        if deep > 8 {
            bail!("tyre '{name}': `like` goes round in circles");
        }
        if let Some(mut t) = own(name) {
            let like = t.remove("like");
            let like = like.as_ref().map(|l| l.as_str().context("like has to be a text")).transpose()?;
            let next: &dyn Fn(&str) -> Option<toml::Table> = if like == Some(name) { &|_| None } else { own };
            let mut base = Self::table(like.unwrap_or("road"), next, deep + 1)?;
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
