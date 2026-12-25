use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BiomeDesc {
    pub name: String,
    pub warm: f32,
    pub moist: f32,
    pub base: f32,
    pub hills: f32,
    pub peaks: f32,
    pub wide: f32,
    pub top: String,
    pub under: String,
    pub deep: i32,
    pub shore: String,
    pub far: String,
    pub tree: Vec<SeatDesc>,
    pub plant: Vec<PlantDesc>,
}
impl Default for BiomeDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            warm: 0.5,
            moist: 0.5,
            base: 48.0,
            hills: 10.0,
            peaks: 0.0,
            wide: 90.0,
            top: "grass".into(),
            under: "dirt".into(),
            deep: 3,
            shore: String::new(),
            far: String::new(),
            tree: vec![],
            plant: vec![],
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SeatDesc {
    pub kind: String,
    pub percent: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlantDesc {
    pub block: String,
    pub percent: f32,
    pub patchy: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OreDesc {
    pub block: String,
    #[serde(rename = "in")]
    pub within: String,
    pub from: i32,
    pub to: i32,
    pub size: i32,
    pub nests: f32,
}
impl Default for OreDesc {
    fn default() -> Self {
        Self { block: String::new(), within: String::new(), from: 1, to: 64, size: 8, nests: 1.0 }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TreeForm {
    #[default]
    Round,
    Cone,
    Wide,
    Bare,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TreeDesc {
    pub log: String,
    pub leaves: String,
    pub tall: [i32; 2],
    pub crown: i32,
    pub form: TreeForm,
}
impl Default for TreeDesc {
    fn default() -> Self {
        Self { log: "log".into(), leaves: "leaves".into(), tall: [4, 6], crown: 2, form: TreeForm::Round }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildDesc {
    pub name: String,
    pub key: BTreeMap<String, String>,
    pub layers: Vec<String>,
    pub every: f32,
    pub biome: Vec<String>,
    pub sunk: i32,
    pub depth: Option<[i32; 2]>,
    pub foot: String,
}
impl Default for BuildDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            key: BTreeMap::new(),
            layers: vec![],
            every: 400.0,
            biome: vec![],
            sunk: 0,
            depth: None,
            foot: String::new(),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CaveDesc {
    pub tunnels: f32,
    pub halls: f32,
    pub wide: f32,
    pub cover: i32,
}
impl Default for CaveDesc {
    fn default() -> Self {
        Self { tunnels: 0.5, halls: 0.3, wide: 40.0, cover: 0 }
    }
}
