use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Clone, PartialEq, Debug, Default, Serialize)]
pub struct Change {
    pub object: String,
    pub key: String,
    pub old: Value,
    pub new: Value,
    pub file: String,
    pub line: u32,
}

#[derive(Clone, PartialEq, Debug, Default, Serialize)]
pub struct Answer {
    pub changed: Vec<Change>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undo: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(flatten)]
    pub more: Map<String, Value>,
}
impl Answer {
    pub fn with(key: &str, value: Value) -> Self {
        Self { more: Map::from_iter([(key.to_string(), value)]), ..Self::default() }
    }
}
