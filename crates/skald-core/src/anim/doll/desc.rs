use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RagdollDesc {
    pub power: f32,
    pub limp: f32,
    pub knock: f32,
    pub stagger: f32,
    pub rise: Option<f32>,
    pub rise_back: String,
    pub rise_front: String,
    pub material: String,
    pub part: BTreeMap<String, PartDesc>,
}
#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    pub radius: Option<f32>,
    pub mass: Option<f32>,
    pub power: Option<f32>,
    pub twist: Option<[f32; 2]>,
    pub side: Option<[f32; 2]>,
    pub bend: Option<[f32; 2]>,
}
impl Default for RagdollDesc {
    fn default() -> Self {
        Self {
            power: 1.0,
            limp: 0.05,
            knock: 0.0,
            stagger: 1.0,
            rise: None,
            rise_back: String::new(),
            rise_front: String::new(),
            material: "flesh".into(),
            part: BTreeMap::new(),
        }
    }
}
