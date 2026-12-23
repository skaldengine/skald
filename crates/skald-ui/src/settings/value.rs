//! Ein Wert in den Einstellungen: ja/nein, Zahl oder Text.
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Val {
    Bool(bool),
    Num(f64),
    Text(String),
}
impl Default for Val {
    fn default() -> Self {
        Self::Bool(false)
    }
}
impl Val {
    pub fn on(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::Num(n) => *n != 0.0,
            Self::Text(t) => !matches!(&t[..], "" | "off" | "false" | "0"),
        }
    }
    pub fn num(&self) -> f32 {
        match self {
            Self::Bool(b) => *b as u8 as f32,
            Self::Num(n) => *n as f32,
            Self::Text(t) => t.parse().unwrap_or(0.0),
        }
    }
    pub fn text(&self) -> &str {
        if let Self::Text(t) = self { t } else { "" }
    }
    /// Text einer Kommandozeile
    pub fn parse(t: &str) -> Self {
        match t {
            "true" | "on" | "yes" => Self::Bool(true),
            "false" | "no" => Self::Bool(false),
            _ => t.parse().map_or_else(|_| Self::Text(t.into()), Self::Num),
        }
    }
    pub(super) fn toml(&self) -> toml::Value {
        match self {
            Self::Bool(b) => (*b).into(),
            Self::Num(n) if n.fract() == 0.0 && n.abs() < 1e9 => (*n as i64).into(),
            Self::Num(n) => (*n).into(),
            Self::Text(t) => t.clone().into(),
        }
    }
    pub(super) fn of(v: &toml::Value) -> Option<Self> {
        Some(match v {
            toml::Value::Boolean(b) => Self::Bool(*b),
            toml::Value::Integer(i) => Self::Num(*i as f64),
            toml::Value::Float(f) => Self::Num(*f),
            toml::Value::String(s) => Self::Text(s.clone()),
            _ => return None,
        })
    }
}
impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Bool(b) => b.fmt(f),
            Self::Num(n) => n.fmt(f),
            Self::Text(t) => t.fmt(f),
        }
    }
}
macro_rules! from {
    ($($t:ty => $v:ident),*) => { $(impl From<$t> for Val {
        fn from(v: $t) -> Self {
            Self::$v(v.into())
        }
    })* };
}
from!(bool => Bool, f64 => Num, f32 => Num, i32 => Num, u32 => Num, &str => Text, String => Text);
