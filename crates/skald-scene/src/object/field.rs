use super::closest;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, PartialEq, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Want {
    #[default]
    Any,
    Number,
    Text,
    YesNo,
    Vector,
    Color,
    List,
    Table,
    Object,
    Objects,
    Function,
    Asset(String),
    Choice(Vec<String>),
    Group(Vec<Field>),
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Range {
    pub least: f64,
    pub most: f64,
    pub unit: String,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Field {
    pub name: String,
    pub want: Want,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub must: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
    pub help: String,
}
impl Field {
    pub fn read(&self, at: &str, value: Value) -> Result<Value, String> {
        match &self.want {
            Want::List | Want::Objects if !value.is_array() && !value.is_object() => Ok(Value::Array(vec![value])),
            Want::Choice(words) => match value.as_str() {
                Some(word) if words.iter().any(|w| w == word) => Ok(value),
                _ => Err(format!("{at} is {value}. There are: {}", words.join(", "))),
            },
            Want::Group(fields) => match value {
                Value::Object(all) => group(fields, at, all).map(Value::Object),
                _ => Err(self.wrong(at, &value)),
            },
            Want::Function => Err(format!("{at} is a function, only a script can give it")),
            want if want.takes(&value) => Ok(value),
            _ => Err(self.wrong(at, &value)),
        }
    }
    fn wrong(&self, at: &str, value: &Value) -> String {
        let have = match value {
            Value::Null => "nothing",
            Value::Bool(_) => "true or false",
            Value::Number(_) => "a number",
            Value::String(_) => "a text",
            Value::Array(_) => "a list",
            Value::Object(_) => "a table",
        };
        format!("{at} has to be {}, not {have}", self.want.words())
    }
}
fn group(fields: &[Field], at: &str, all: Map<String, Value>) -> Result<Map<String, Value>, String> {
    let read = |(key, value): (String, Value)| match fields.iter().find(|f| f.name == key) {
        Some(field) => Ok((key.clone(), field.read(&format!("{at}.{key}"), value)?)),
        None => Err(unknown(at, &key, fields)),
    };
    all.into_iter().map(read).collect()
}
pub(super) fn unknown(at: &str, key: &str, fields: &[Field]) -> String {
    let names = || fields.iter().map(|f| f.name.as_str());
    match closest(key, names()) {
        Some(near) => format!("{at} has no key '{key}', did you mean '{near}'?"),
        None => format!("{at} has no key '{key}'. Its keys: {}", names().collect::<Vec<_>>().join(", ")),
    }
}
impl Want {
    pub fn takes(&self, value: &Value) -> bool {
        let numbers = |least: usize, most: usize| {
            let list = value.as_array().filter(|l| (least..=most).contains(&l.len()));
            list.is_some_and(|l| l.iter().all(Value::is_number))
        };
        match self {
            Self::Any => true,
            Self::Number => value.is_number(),
            Self::Text | Self::Object | Self::Asset(_) => value.is_string(),
            Self::YesNo => value.is_boolean(),
            Self::Vector => numbers(2, 3),
            Self::Color => numbers(3, 4),
            Self::List | Self::Objects => value.is_array(),
            Self::Table | Self::Group(_) => value.is_object(),
            Self::Choice(words) => value.as_str().is_some_and(|v| words.iter().any(|w| w == v)),
            Self::Function => false,
        }
    }
    fn words(&self) -> &'static str {
        match self {
            Self::Any => "a value",
            Self::Number => "a number",
            Self::Text | Self::Choice(_) => "a text",
            Self::YesNo => "true or false",
            Self::Vector => "a vector like [0, 1, 0]",
            Self::Color => "a colour like [1, 0.5, 0]",
            Self::List => "a list",
            Self::Table | Self::Group(_) => "a table",
            Self::Object => "the name of an object",
            Self::Objects => "a list of names of objects",
            Self::Function => "a function",
            Self::Asset(_) => "the name of a file",
        }
    }
}
