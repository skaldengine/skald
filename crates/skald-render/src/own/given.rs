//! Werte für einen Shader des Spiels, wie sie in `materials.toml` stehen oder ein Skript sie setzt.
use super::{Kind, OwnShader, OwnValue};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "a value for a shader is a number, true or false, a list of numbers or the name of a texture set"
)]
pub enum Given {
    Flag(bool),
    Number(f32),
    Many(Vec<f32>),
    /// Name eines Textursatzes oder eines Bildes, in das ein Schritt der Szene schreibt
    Name(String),
}
/// Werte nach Namen
pub type Shade = BTreeMap<String, Given>;

impl Given {
    /// Die Zahlen dieses Werts, oder was daran nicht stimmt. Bilder werden später zu Nummern
    pub(super) fn numbers(&self, v: &OwnValue) -> Result<[f32; 4]> {
        let n = v.kind.size();
        let mut out = [0.0; 4];
        match (self, v.kind) {
            (Self::Name(_), Kind::Image | Kind::Picture) => {}
            (Self::Flag(b), Kind::Bool) => out[0] = *b as u8 as f32,
            (Self::Number(x), Kind::Bool) => out[0] = (*x != 0.0) as u8 as f32,
            (Self::Number(x), Kind::Int) => out[0] = x.round(),
            (Self::Number(x), Kind::Float(_)) => out[..n].fill(*x),
            (Self::Many(m), Kind::Float(_)) if m.len() == n => out[..n].copy_from_slice(m),
            // Eine Farbe ohne Deckkraft
            (Self::Many(m), Kind::Float(4)) if m.len() == 3 => {
                out = [m[0], m[1], m[2], 1.0];
            }
            _ => bail!("'{}' has to be {}", v.name, v.kind.wants()),
        }
        ensure!(out.iter().all(|x| x.is_finite()), "'{}' is not a finite number", v.name);
        Ok(out)
    }
}
impl OwnValue {
    /// Die Vorgabe, wie sie in `materials.toml` stünde
    pub fn given(&self) -> Given {
        let d = self.default;
        match self.kind {
            Kind::Image | Kind::Grid | Kind::Picture => Given::Name(String::new()),
            Kind::Bool => Given::Flag(d[0] != 0.0),
            Kind::Int | Kind::Float(1) => Given::Number(d[0]),
            Kind::Float(n) => Given::Many(d[..n].to_vec()),
        }
    }
}
impl OwnShader {
    /// Alle seine Werte: was genannt ist, sonst die Vorgabe
    pub fn every(&self, s: &Shade) -> Shade {
        let all = self.values.iter().filter(|v| v.kind != Kind::Grid);
        all.map(|v| (v.name.clone(), s.get(&v.name).cloned().unwrap_or_else(|| v.given()))).collect()
    }
    pub fn value(&self, name: &str) -> Result<(usize, &OwnValue)> {
        let k = self.values.iter().position(|v| v.name == name);
        let Some(k) = k else {
            let all: Vec<_> = self.values.iter().map(|v| v.name.as_str()).collect();
            let has = if all.is_empty() { "no values".into() } else { format!("only {}", all.join(", ")) };
            bail!("{} has no value '{name}', it has {has}. Add it to `struct Values`", self.label)
        };
        Ok((k, &self.values[k]))
    }
    /// Passen diese Werte zu ihm?
    pub fn check(&self, s: &Shade) -> Result<()> {
        s.iter().try_for_each(|(name, g)| self.fits(name, g))
    }
    /// Hat er diesen Wert, und ist er von dieser Art?
    pub fn fits(&self, name: &str, g: &Given) -> Result<()> {
        g.numbers(self.value(name)?.1).map(drop)
    }
    /// Textursätze, die er mit diesen Werten braucht
    pub fn sets<'a>(&'a self, s: &'a Shade) -> impl Iterator<Item = &'a String> {
        self.values.iter().filter(|v| v.kind == Kind::Image).filter_map(|v| match s.get(&v.name) {
            Some(Given::Name(n)) if !n.is_empty() => Some(n),
            _ => None,
        })
    }
}
/// Textursätze aus Werten, ohne den Shader zu kennen: Nur Namen können welche sein
pub(crate) fn names(s: &Shade) -> impl Iterator<Item = &String> {
    s.values().filter_map(|g| match g {
        Given::Name(n) if !n.is_empty() => Some(n),
        _ => None,
    })
}
