//! Angaben eines Befehls: wie sie beschrieben werden und wie ein Befehl sie aus dem JSON liest.
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Text,
    Num,
    Bool,
    Vec3,
    /// Mit Komma getrennt
    List,
}
#[derive(Clone, Copy)]
pub struct Arg {
    pub name: &'static str,
    pub kind: Kind,
    pub need: bool,
    pub help: &'static str,
}
/// Angabe, die fehlen darf
pub const fn may(name: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { name, kind, need: false, help }
}
/// Pflichtangabe
pub const fn must(name: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { name, kind, need: true, help }
}

/// Was der Aufrufer mitgeschickt hat
pub struct Args<'a>(pub &'a Map<String, Value>);
impl Args<'_> {
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.0.get(k)
    }
    pub fn num(&self, k: &str) -> Option<f32> {
        self.get(k).and_then(|v| v.as_f64()).map(|v| v as f32)
    }
    pub fn text(&self, k: &str) -> Option<&str> {
        self.get(k).and_then(|v| v.as_str())
    }
    /// Text einer Pflichtangabe
    pub fn need_text(&self, k: &str) -> Result<&str> {
        self.text(k).with_context(|| format!("{k}: expected text"))
    }
    pub fn yes_no(&self, k: &str) -> Option<bool> {
        self.get(k).and_then(|v| v.as_bool())
    }
    pub fn yes(&self, k: &str) -> bool {
        self.yes_no(k).unwrap_or(false)
    }
    pub fn list(&self, k: &str) -> Vec<String> {
        match self.get(k) {
            Some(Value::Array(v)) => v.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), String::from)).collect(),
            Some(Value::String(s)) => s.split(',').map(|s| s.trim().to_string()).collect(),
            Some(v) => vec![v.to_string()],
            None => vec![],
        }
    }
    pub fn floats<const N: usize>(&self, k: &str) -> Result<Option<[f32; N]>> {
        let n: Vec<f32> = match self.get(k) {
            None => return Ok(None),
            Some(Value::Array(v)) => v.iter().filter_map(|v| v.as_f64()).map(|v| v as f32).collect(),
            Some(Value::String(s)) => s.split([',', ';']).filter_map(|s| s.trim().parse().ok()).collect(),
            _ => vec![],
        };
        n.try_into().map(Some).map_err(|_| anyhow::anyhow!("{k}: expected {N} numbers"))
    }
    /// Ausgabedatei aus `out`, sonst `name` im Ordner des Dev-Modus
    pub fn out(&self, dir: &Path, name: &str) -> PathBuf {
        self.text("out").map(PathBuf::from).unwrap_or_else(|| dir.join(name))
    }
}
