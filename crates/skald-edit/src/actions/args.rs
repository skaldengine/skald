use serde_json::{Map, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Address,
    Addresses,
    Text,
    Texts,
    Number,
    YesNo,
    Vector,
    Pairs,
    Any,
    Choice(&'static [&'static str]),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Arg {
    pub name: &'static str,
    pub kind: Kind,
    pub must: bool,
    pub flag: bool,
    pub help: &'static str,
}
impl Arg {
    pub const fn must(name: &'static str, kind: Kind, help: &'static str) -> Self {
        Self { name, kind, must: true, flag: false, help }
    }
    pub const fn may(name: &'static str, kind: Kind, help: &'static str) -> Self {
        Self { name, kind, must: false, flag: false, help }
    }
    pub const fn flag(name: &'static str, kind: Kind, help: &'static str) -> Self {
        Self { name, kind, must: false, flag: true, help }
    }
    pub fn check(&self, value: &Value) -> Result<(), String> {
        let texts = |v: &Value| v.as_array().is_some_and(|l| l.iter().all(Value::is_string));
        let numbers = |v: &Value| v.as_array().is_some_and(|l| l.len() == 3 && l.iter().all(Value::is_number));
        let (fits, words) = match self.kind {
            Kind::Address if value.is_array() => {
                (false, "one text, and a pattern in it takes several: coin* or tag:coin")
            }
            Kind::Address => (value.is_string(), "the address of an object"),
            Kind::Addresses => (value.is_string() || texts(value), "one or more addresses of objects"),
            Kind::Text => (value.is_string(), "a text"),
            Kind::Texts => (value.is_string() || texts(value), "one or more texts"),
            Kind::Number => (value.is_number(), "a number"),
            Kind::YesNo => (value.is_boolean(), "true or false"),
            Kind::Vector => (numbers(value), "a vector of three numbers"),
            Kind::Pairs => (value.is_object(), "pairs of key and value"),
            Kind::Any => (true, "a value"),
            Kind::Choice(all) => {
                let fits = value.as_str().is_some_and(|v| all.contains(&v));
                return if fits { Ok(()) } else { Err(format!("{} has to be one of {}", self.name, all.join(", "))) };
            }
        };
        if fits { Ok(()) } else { Err(format!("{} has to be {words}", self.name)) }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Args(pub Map<String, Value>);
impl Args {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }
    pub fn text(&self, name: &str) -> Option<&str> {
        self.get(name)?.as_str()
    }
    pub fn number(&self, name: &str) -> Option<f64> {
        self.get(name)?.as_f64()
    }
    pub fn yes(&self, name: &str) -> bool {
        self.get(name).and_then(Value::as_bool).unwrap_or(false)
    }
}
impl From<Value> for Args {
    fn from(value: Value) -> Self {
        match value {
            Value::Object(all) => Self(all),
            _ => Self::default(),
        }
    }
}
