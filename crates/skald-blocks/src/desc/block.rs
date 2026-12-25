use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeDesc {
    #[default]
    Cube,
    Slab,
    Cross,
    Post,
    Liquid,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LightDesc {
    pub color: [f32; 3],
    pub power: f32,
    pub range: f32,
}
impl Default for LightDesc {
    fn default() -> Self {
        Self { color: [1.0, 0.72, 0.42], power: 3.0, range: 12.0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BlockDesc {
    pub material: String,
    pub top: String,
    pub bottom: String,
    pub shape: ShapeDesc,
    pub solid: Option<bool>,
    pub clear: bool,
    pub hard: f32,
    pub tool: String,
    pub drop: String,
    pub falls: bool,
    pub stands: bool,
    pub light: Option<LightDesc>,
    pub sound: String,
    pub title: String,
}
impl Default for BlockDesc {
    fn default() -> Self {
        Self {
            material: String::new(),
            top: String::new(),
            bottom: String::new(),
            shape: ShapeDesc::Cube,
            solid: None,
            clear: false,
            hard: 1.0,
            tool: String::new(),
            drop: String::new(),
            falls: false,
            stands: false,
            light: None,
            sound: "stone".into(),
            title: String::new(),
        }
    }
}
