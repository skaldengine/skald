//! Waren, Rezepte, Karren, Handel, Feuer.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoodsDesc {
    pub price: f32,
    /// Anteil je Tag, der in den Lagern verdirbt
    pub spoils: f32,
    pub color: [f32; 3],
    /// Fließt durch Rohre statt auf Bändern zu liegen
    pub flows: bool,
    /// Wie ein Stück auf dem Band aussieht
    pub model: String,
}
impl Default for GoodsDesc {
    fn default() -> Self {
        Self { price: 1.0, spoils: 0.0, color: [0.8, 0.7, 0.5], flows: false, model: String::new() }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecipeDesc {
    pub from: BTreeMap<String, f32>,
    pub makes: BTreeMap<String, f32>,
    pub hours: f32,
    /// Genauer als `hours`, für Maschinen
    pub seconds: Option<f32>,
}
impl Default for RecipeDesc {
    fn default() -> Self {
        Self { from: BTreeMap::new(), makes: BTreeMap::new(), hours: 1.0, seconds: None }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CartDesc {
    pub holds: f32,
    pub speed: f32,
    pub length: f32,
    pub look: String,
}
impl Default for CartDesc {
    fn default() -> Self {
        Self { holds: 20.0, speed: 3.0, length: 6.0, look: String::new() }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeDesc {
    pub at: String,
    pub buys: BTreeMap<String, f32>,
    pub sells: BTreeMap<String, f32>,
    /// Einheiten je Ware und Tag
    pub most: f32,
}
impl Default for TradeDesc {
    fn default() -> Self {
        Self { at: "gate".into(), buys: BTreeMap::new(), sells: BTreeMap::new(), most: 200.0 }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FireDesc {
    pub per_year: f32,
    pub spread: f32,
    pub at: String,
}
impl Default for FireDesc {
    fn default() -> Self {
        Self { per_year: 4.0, spread: 1.0, at: String::new() }
    }
}
