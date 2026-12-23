//! `[building.<name>]`.
use super::FieldDesc;
use crate::rule::Formula;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildingDesc {
    pub size: [f32; 2],
    pub homes: u32,
    pub workers: u32,
    pub recipes: Vec<String>,
    pub sells: Vec<String>,
    /// Waren, die es für andere bereithält
    pub keeps: Vec<String>,
    pub store: f32,
    /// Einzelne Waren, von denen mehr oder weniger hineinpasst
    pub stores: BTreeMap<String, f32>,
    pub room: u32,
    pub tags: Vec<String>,
    pub open: [f32; 2],
    pub cost: Cost,
    pub upkeep: f32,
    pub carts: Option<u32>,
    pub uses: BTreeMap<String, f32>,
    pub gives: BTreeMap<String, f32>,
    pub spreads: BTreeMap<String, Emit>,
    pub wants: BTreeMap<String, f32>,
    pub burns: f32,
    pub far: bool,
    pub on: Option<Formula>,
    pub looks: Vec<String>,
    /// Woran Figuren anstoßen
    pub solid: Solid,
    /// Woraus es raucht: eine Stelle je Aussehen oder eine für alle
    pub chimneys: Vec<[f32; 3]>,
    pub spots: Vec<[f32; 3]>,
    /// Leuchtende Flächen leuchten nur, wenn es dunkel und jemand wach ist
    pub lights: bool,
    /// Material des Bodens um das Haus
    pub yard: String,
    /// So weit reicht er über das Haus hinaus
    pub yard_width: f32,
    pub fields: BTreeMap<String, FieldDesc>,
    /// Die Stadt zahlt Löhne und Unterhalt: Schule, Wache
    pub public: bool,
}
impl Default for BuildingDesc {
    fn default() -> Self {
        Self {
            size: [8.0, 8.0],
            homes: 0,
            workers: 0,
            recipes: vec![],
            sells: vec![],
            keeps: vec![],
            store: 40.0,
            stores: BTreeMap::new(),
            room: 20,
            tags: vec![],
            open: [0.0, 24.0],
            cost: Cost::default(),
            upkeep: 0.0,
            carts: None,
            uses: BTreeMap::new(),
            gives: BTreeMap::new(),
            spreads: BTreeMap::new(),
            wants: BTreeMap::new(),
            burns: 0.0,
            far: false,
            on: None,
            looks: vec![],
            solid: Solid::Box,
            chimneys: vec![],
            spots: vec![],
            lights: false,
            yard: String::new(),
            yard_width: 1.4,
            fields: BTreeMap::new(),
            public: false,
        }
    }
}
/// Körper eines Hauses für Figuren und das Netz der Wege
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Solid {
    /// Ein Quader, so groß wie das Modell
    #[default]
    Box,
    /// Seine Dreiecke, für Hallen und Tore
    Model,
    /// Man geht hindurch
    None,
}
/// Geld und Waren
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(transparent)]
pub struct Cost(pub BTreeMap<String, f32>);
impl Cost {
    pub fn money(&self) -> f32 {
        self.0.get("money").copied().unwrap_or(0.0)
    }
    pub fn goods(&self) -> impl Iterator<Item = &String> {
        self.0.keys().filter(|k| *k != "money")
    }
}
/// Was ein Haus an seine Umgebung abgibt: Menge je Sekunde, dazu der Umkreis in Metern
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emit(pub f32, pub f32);
impl<'de> Deserialize<'de> for Emit {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum How {
            One(f32),
            Wide([f32; 2]),
        }
        Ok(match How::deserialize(d)? {
            How::One(v) => Self(v, 0.0),
            How::Wide([v, r]) => Self(v, r),
        })
    }
}
