use super::{Kind, OwnShader, OwnValue};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "a value for a shader is a number, true or false, a list of numbers, the name of a texture set, \
                 or in a material a texture set with the metres it covers like { set = \"cliff\", size = 30 }"
)]
pub enum Given {
    Flag(bool),
    Number(f32),
    Many(Vec<f32>),
    Name(String),
    Laid(Laid),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub set: String,
    pub size: f32,
}
pub type Shade = BTreeMap<String, Given>;

impl Given {
    fn laid(&self) -> Option<(&String, Option<f32>)> {
        let (set, size) = match self {
            Self::Name(n) => (n, None),
            Self::Laid(l) => (&l.set, Some(l.size)),
            _ => return None,
        };
        (!set.is_empty()).then_some((set, size))
    }
    pub(super) fn numbers(&self, v: &OwnValue) -> Result<[f32; 4]> {
        let n = v.kind.size();
        let mut out = [0.0; 4];
        match (self, v.kind) {
            (Self::Name(_), Kind::Image | Kind::Picture) => {}
            (Self::Laid(l), Kind::Image) => ensure!(
                l.size.is_finite() && l.size > 0.0,
                "'{}': size is how many metres the picture covers, above 0",
                v.name
            ),
            (Self::Flag(b), Kind::Bool) => out[0] = *b as u8 as f32,
            (Self::Number(x), Kind::Bool) => out[0] = (*x != 0.0) as u8 as f32,
            (Self::Number(x), Kind::Int) => out[0] = x.round(),
            (Self::Number(x), Kind::Float(_)) => out[..n].fill(*x),
            (Self::Many(m), Kind::Float(_)) if m.len() == n => out[..n].copy_from_slice(m),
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
    pub fn check(&self, s: &Shade) -> Result<()> {
        s.iter().try_for_each(|(name, g)| self.takes(name, g))
    }
    pub fn takes(&self, name: &str, g: &Given) -> Result<()> {
        g.numbers(self.value(name)?.1).map(drop)
    }
    pub fn fits(&self, name: &str, g: &Given) -> Result<()> {
        self.takes(name, g)?;
        ensure!(
            !matches!(g, Given::Laid(_)),
            "'{name}': a texture set has a size only in the `values` of a material. Write only its name here"
        );
        Ok(())
    }
    pub fn laid<'a>(&'a self, s: &'a Shade) -> impl Iterator<Item = (&'a String, Option<f32>)> {
        self.values.iter().filter(|v| v.kind == Kind::Image).filter_map(|v| s.get(&v.name)?.laid())
    }
    pub fn unset<'a>(&'a self, s: &'a Shade) -> impl Iterator<Item = &'a String> {
        self.values.iter().filter(|v| v.kind == Kind::Image && !s.contains_key(&v.name)).map(|v| &v.name)
    }
}
pub(crate) fn laid(s: &Shade) -> impl Iterator<Item = (&String, Option<f32>)> {
    s.values().filter_map(Given::laid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{On, ShaderFile, Shelf};
    fn shade(t: &str) -> Shade {
        serde_json::from_str(t).unwrap()
    }
    fn shader() -> OwnShader {
        let text = "struct Values {\n    Image view;\n    float much = 0;\n    Picture soft;\n};\n\
                    void surface(inout Surface s, Point p, Values v) { s.color = v.view.color(p).rgb; }\n";
        let (name, label) = ("far".to_string(), "shaders/far.slang".to_string());
        let file = ShaderFile { path: name.clone().into(), name, label, text: Some(text.into()), on: On::NONE };
        Shelf::load(&[file]).shaders.remove(0)
    }
    #[test]
    fn a_texture_set_can_say_how_many_metres_it_covers() {
        let (o, far) = (shader(), shade(r#"{"view": {"set": "peaks", "size": 3000}}"#));
        o.check(&far).unwrap();
        assert_eq!(o.laid(&far).collect::<Vec<_>>(), [(&"peaks".to_string(), Some(3000.0))]);
        assert_eq!(o.laid(&shade(r#"{"view": "peaks"}"#)).collect::<Vec<_>>(), [(&"peaks".to_string(), None)]);
        assert_eq!(serde_json::to_value(&far).unwrap()["view"]["set"], "peaks");
        assert_eq!(laid(&shade(r#"{"view": {"set": "", "size": 1}, "much": 2}"#)).count(), 0);
    }
    #[test]
    fn a_size_has_to_make_sense() {
        let why = |t: &str| shader().check(&shade(t)).unwrap_err().to_string();
        assert!(why(r#"{"view": {"set": "peaks", "size": 0}}"#).contains("above 0"));
        assert!(why(r#"{"much": {"set": "peaks", "size": 3}}"#).contains("'much' has to be"));
        assert!(why(r#"{"soft": {"set": "peaks", "size": 3}}"#).contains("'soft' has to be"));
        let wrong = |t: &str| serde_json::from_str::<Shade>(t).unwrap_err().to_string();
        assert!(wrong(r#"{"view": {"set": "peaks", "metres": 3}}"#).contains("size = 30"));
        assert!(wrong(r#"{"view": {"set": "peaks"}}"#).contains("size = 30"));
    }
    #[test]
    fn outside_of_a_material_a_size_is_an_error() {
        let g = Given::Laid(Laid { set: "peaks".into(), size: 3.0 });
        assert!(shader().fits("view", &g).unwrap_err().to_string().contains("only in the `values` of a material"));
        shader().fits("view", &Given::Name("peaks".into())).unwrap();
    }
}
