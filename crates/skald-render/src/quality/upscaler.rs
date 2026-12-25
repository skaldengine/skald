use serde::{Deserialize, Serialize};

pub const MODES: [(&str, f32); 5] =
    [("native", 1.0), ("quality", 0.667), ("balanced", 0.588), ("performance", 0.5), ("ultra", 0.334)];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Upscaler {
    pub id: String,
    pub label: String,
    pub modes: Vec<(String, f32)>,
    pub frames: Vec<u32>,
    pub note: String,
    pub missing: Option<String>,
}
impl Upscaler {
    pub fn scale(&self, mode: &str) -> Option<f32> {
        self.modes.iter().find(|m| m.0 == mode).map(|m| m.1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Upscaling {
    pub name: String,
    pub mode: String,
    pub frames: u32,
}
impl Default for Upscaling {
    fn default() -> Self {
        Self { name: "skald".into(), mode: "auto".into(), frames: 0 }
    }
}
