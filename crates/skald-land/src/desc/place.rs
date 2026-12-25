use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Where {
    pub at: Option<[f32; 2]>,
    pub radius: f32,
    pub area: Vec<[f32; 2]>,
    pub soft: f32,
    pub height: Option<[f32; 2]>,
    pub slope: Option<[f32; 2]>,
    pub faces: Option<[f32; 2]>,
    pub moist: Option<[f32; 2]>,
    pub light: Option<[f32; 2]>,
    pub curve: Option<[f32; 2]>,
    pub cover: Option<[f32; 2]>,
    pub near: BTreeMap<String, f32>,
    pub away: BTreeMap<String, f32>,
    pub noise: Option<[f32; 2]>,
    pub fade: f32,
    pub ragged: f32,
}
impl Default for Where {
    fn default() -> Self {
        Self {
            at: None,
            radius: 0.0,
            area: vec![],
            soft: 20.0,
            height: None,
            slope: None,
            faces: None,
            moist: None,
            light: None,
            curve: None,
            cover: None,
            near: BTreeMap::new(),
            away: BTreeMap::new(),
            noise: None,
            fade: 0.15,
            ragged: 0.6,
        }
    }
}
impl Where {
    pub fn everywhere(&self) -> bool {
        *self == Self { soft: self.soft, fade: self.fade, radius: self.radius, ragged: self.ragged, ..Self::default() }
    }
}
