use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct DecalDesc {
    pub color: f32,
    pub normal: f32,
    pub rough: f32,
    pub metal: f32,
    pub wet: f32,
    pub edge: f32,
    pub ragged: f32,
    pub angle: f32,
    pub cells: [u32; 2],
}
impl Default for DecalDesc {
    fn default() -> Self {
        Self {
            color: 1.0,
            normal: 1.0,
            rough: 1.0,
            metal: 1.0,
            wet: 0.0,
            edge: 0.0,
            ragged: 0.0,
            angle: 70.0,
            cells: [1, 1],
        }
    }
}
