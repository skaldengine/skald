use super::{Package, Packages, files, valid_name};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};
use toml::{Table, Value};

pub const FILE: &str = "folders.toml";
const OF_ENGINE: [&str; 6] = ["scenes", "scripts", "prefabs", "screens", "bots", "packages"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    Number,
    Text,
    Choice,
    Switch,
    List,
    Table,
    Any,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub name: String,
    pub want: Want,
    pub default: Option<Value>,
    pub need: bool,
    pub help: String,
    pub choice: Vec<String>,
    pub range: Option<[f64; 2]>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Top,
    Table,
    List,
    Named,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub shape: Shape,
    pub keys: Vec<Key>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub dir: String,
    pub title: String,
    pub page: String,
    pub open: bool,
    pub parts: Vec<Part>,
    pub from: Option<String>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Written {
    title: String,
    page: String,
    open: bool,
    keys: Table,
    table: BTreeMap<String, Table>,
    list: BTreeMap<String, Table>,
    named: BTreeMap<String, Table>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenKey {
    default: Option<Value>,
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    need: bool,
    #[serde(default)]
    help: String,
    #[serde(default)]
    choice: Vec<String>,
    range: Option<[f64; 2]>,
}

impl Want {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "number" => Self::Number,
            "text" => Self::Text,
            "yes/no" => Self::Switch,
            "list" => Self::List,
            "table" => Self::Table,
            "any" => Self::Any,
            _ => return None,
        })
    }
    fn of(v: &Value) -> Self {
        match v {
            Value::Integer(_) | Value::Float(_) => Self::Number,
            Value::String(_) => Self::Text,
            Value::Boolean(_) => Self::Switch,
            Value::Array(_) => Self::List,
            Value::Table(_) => Self::Table,
            Value::Datetime(_) => Self::Any,
        }
    }
    pub fn takes(self, v: &Value) -> bool {
        let is = Self::of(v);
        self == Self::Any || self == is || self == Self::Choice && is == Self::Text
    }
    pub fn said(self) -> &'static str {
        match self {
            Self::Number => "a number",
            Self::Text => "a text in quotes",
            Self::Choice => "one of its words in quotes",
            Self::Switch => "true or false",
            Self::List => "a list in [ ]",
            Self::Table => "a table",
            Self::Any => "a value",
        }
    }
}
impl Key {
    fn read(name: &str, v: &Value) -> Result<Self> {
        let told = WrittenKey::deserialize(v.clone()).with_context(|| {
            format!("{name} is described by a table such as {{ default = 1, help = \"what it does\" }}")
        })?;
        let kind = told.kind.as_deref();
        let want = match (kind.map(|k| (k, Want::named(k))), &told.default) {
            (Some((k, None)), _) => {
                bail!("{name}: there is no type \"{k}\". Possible: number, text, yes/no, list, table, any")
            }
            _ if !told.choice.is_empty() => Want::Choice,
            (Some((_, Some(want))), _) => want,
            (None, Some(v)) => Want::of(v),
            (None, None) => {
                bail!("{name}: write default = … or type = \"text\", so that Skald knows what belongs there")
            }
        };
        if let Some(v) = &told.default {
            ensure!(want.takes(v), "{name}: the default has to be {}", want.said());
            let known = v.as_str().is_none_or(|t| told.choice.is_empty() || told.choice.iter().any(|c| c == t));
            ensure!(known, "{name}: the default {v} is not in its choice");
        }
        ensure!(told.range.is_none() || want == Want::Number, "{name}: only a number can have a range");
        let WrittenKey { default, need, help, choice, range, .. } = told;
        Ok(Self { name: name.into(), want, default, need, help, choice, range })
    }
}
impl Part {
    fn read(name: &str, shape: Shape, keys: &Table) -> Result<Self> {
        let keys = keys.iter().map(|(k, v)| Key::read(k, v)).collect::<Result<_>>()?;
        Ok(Self { name: name.into(), shape, keys })
    }
    pub fn label(&self) -> String {
        match self.shape {
            Shape::Top => String::new(),
            Shape::Table => format!("[{}]", self.name),
            Shape::List => format!("[[{}]]", self.name),
            Shape::Named => format!("[{}.*]", self.name),
        }
    }
}
impl Form {
    fn read(dir: &str, w: &Written, from: Option<&str>) -> Result<Self> {
        ensure!(valid_name(dir), "'{dir}' cannot be a folder here, its name has only a-z, 0-9 and _");
        ensure!(!OF_ENGINE.contains(&dir), "{dir}/ belongs to the engine, choose another folder");
        let mut parts = vec![Part::read("", Shape::Top, &w.keys)?];
        for (of, shape) in [(&w.table, Shape::Table), (&w.list, Shape::List), (&w.named, Shape::Named)] {
            for (name, keys) in of {
                let taken = w.keys.contains_key(name) || parts.iter().any(|p| p.name == *name);
                ensure!(!taken, "'{name}' is described twice, leave out one of the two");
                parts.push(Part::read(name, shape, keys).with_context(|| format!("[{name}]"))?);
            }
        }
        let (title, page) = (w.title.clone(), w.page.clone());
        Ok(Self { dir: dir.into(), title, page, open: w.open, parts, from: from.map(String::from) })
    }
    pub fn top(&self) -> &Part {
        &self.parts[0]
    }
    pub fn below(&self) -> &[Part] {
        &self.parts[1..]
    }
}

fn read(at: &Path, from: Option<&str>) -> Result<Vec<Form>> {
    if !files::exists(at) {
        return Ok(vec![]);
    }
    let wrong = || format!("error in {}", at.display());
    let all: BTreeMap<String, Written> = toml::from_str(&files::read_to_string(at)?).with_context(wrong)?;
    let one = |(dir, w): (&String, &Written)| Form::read(dir, w, from).with_context(|| format!("[{dir}]"));
    all.iter().map(one).collect::<Result<_>>().with_context(wrong)
}
impl Package {
    pub fn folders(&self) -> Result<Vec<Form>> {
        read(&files::within(&self.dir, FILE)?, Some(&self.info.name))
    }
}
impl Packages {
    pub fn folders(&self) -> (Vec<Form>, Vec<String>) {
        let (mut all, mut wrong) = (vec![], vec![]);
        let own = files::within(&self.game, FILE).map_err(Into::into).and_then(|p| read(&p, None));
        for forms in std::iter::once(own).chain(self.list.iter().map(Package::folders)) {
            match forms {
                Ok(forms) => {
                    let new: Vec<Form> =
                        forms.into_iter().filter(|f| !all.iter().any(|a: &Form| a.dir == f.dir)).collect();
                    all.extend(new);
                }
                Err(e) => wrong.push(format!("{e:#}")),
            }
        }
        (all, wrong)
    }
}

#[cfg(test)]
mod tests;
