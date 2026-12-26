use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub object: String,
    pub key: String,
    pub old: Value,
    pub new: Value,
    pub file: String,
    #[serde(skip_serializing_if = "is_unknown")]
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
fn is_unknown(line: &u32) -> bool {
    *line == 0
}
impl Answer {
    pub fn with(key: &str, value: Value) -> Self {
        Self { more: Map::from_iter([(key.to_string(), value)]), ..Self::default() }
    }
}
