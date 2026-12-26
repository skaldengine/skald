use super::{At, Fault, Field, field::unknown};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fmt};

pub const CALLS: [&str; 7] = ["start", "enable", "tick", "draw", "disable", "removed", "touched"];

#[derive(Clone, PartialEq, Debug)]
pub struct Stated {
    pub value: Value,
    pub at: At,
}
pub type Values = BTreeMap<String, Stated>;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Deserialize, Serialize)]
#[serde(from = "String", into = "String")]
pub enum Owner {
    #[default]
    Engine,
    Game,
    Package(String),
}
impl From<String> for Owner {
    fn from(word: String) -> Self {
        match word.as_str() {
            "engine" => Self::Engine,
            "game" => Self::Game,
            _ => Self::Package(word),
        }
    }
}
impl From<Owner> for String {
    fn from(owner: Owner) -> Self {
        owner.to_string()
    }
}
impl fmt::Display for Owner {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Engine => "engine",
            Self::Game => "game",
            Self::Package(name) => name,
        })
    }
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Component {
    pub name: String,
    pub from: Owner,
    pub help: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
    pub fields: Vec<Field>,
}
impl Component {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }
    pub fn read(&self, key: &str, value: Value, at: &At) -> Result<Stated, Fault> {
        let place = format!("{}.{key}", self.name);
        let value = match self.field(key) {
            Some(field) => field.read(&place, value),
            None if key == "active" && value.is_boolean() => Ok(value),
            None if key == "active" => Err(format!("{place} has to be true or false")),
            None => Err(unknown(&self.name, key, &self.fields)),
        };
        value.map(|value| Stated { value, at: at.clone() }).map_err(|text| at.fault(text))
    }
    pub fn read_short(&self, value: Value, at: &At) -> Result<Option<Values>, Fault> {
        let main = self.main.as_deref().and_then(|name| self.field(name));
        match (main, &value) {
            (Some(field), v) if field.want.takes(v) => {}
            (_, Value::Bool(on)) => return Ok(on.then(Values::new)),
            (Some(_), _) => {}
            (None, _) => return at.fail(format!("{0} has to be a table: {0} = {{ … }}", self.name)),
        }
        let name = self.main.as_deref().unwrap_or_default();
        Ok(Some(Values::from([(name.to_string(), self.read(name, value, at)?)])))
    }
    pub fn table(&self, value: &Value) -> Map<String, Value> {
        let main = self.main.as_deref().and_then(|name| self.field(name));
        match (value, main) {
            (Value::Object(all), _) => all.clone(),
            (value, Some(main)) if main.want.takes(value) => Map::from_iter([(main.name.clone(), value.clone())]),
            _ => Map::new(),
        }
    }
    pub fn missing(&self, stated: &Values) -> Option<&Field> {
        self.fields.iter().find(|f| f.must && !stated.contains_key(&f.name))
    }
    pub fn full(&self, stated: &Values) -> Map<String, Value> {
        let defaults = self.fields.iter().filter_map(|f| Some((f.name.clone(), f.default.clone()?)));
        let own = stated.iter().map(|(name, s)| (name.clone(), s.value.clone()));
        [("active".to_string(), Value::Bool(true))].into_iter().chain(defaults).chain(own).collect()
    }
}
