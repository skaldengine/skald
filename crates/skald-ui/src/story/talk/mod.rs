mod build;
mod line;
mod tree;

use crate::texts::line_key;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Op {
    Line(Line),
    Run { code: String, at: usize },
    Jump { to: usize },
    Away { file: String, node: String },
    Call { to: usize, file: Option<String>, node: String },
    Back,
    Test { code: String, to: usize, at: usize },
    Choose { list: Vec<Choice>, timer: Option<f32>, late: Option<usize>, after: usize },
    Vary { mode: String, id: String, list: Vec<usize> },
    Stage { name: String, args: Vec<String>, at: usize },
    Node { name: String },
    Stop,
}
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Line {
    pub who: String,
    pub text: String,
    pub key: String,
    pub moods: Vec<String>,
    pub tags: BTreeMap<String, String>,
    pub at: usize,
}
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Choice {
    pub text: String,
    pub key: String,
    pub say: Option<Line>,
    pub sticky: bool,
    pub cond: Option<String>,
    pub tags: BTreeMap<String, String>,
    pub id: String,
    pub to: usize,
    pub at: usize,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Talk {
    pub name: String,
    pub ops: Vec<Op>,
    pub nodes: BTreeMap<String, usize>,
    pub stamp: String,
}

impl Talk {
    pub fn parse(file: &str, text: &str, cast: &[String]) -> Result<Self> {
        let nodes = tree::read(text, cast).with_context(|| format!("dialogue/{file}.talk"))?;
        let mut t = build::build(file, &nodes).with_context(|| format!("dialogue/{file}.talk"))?;
        t.stamp = line_key("", text);
        Ok(t)
    }
    pub fn texts(&self) -> Vec<(String, String, String)> {
        let mut out = vec![];
        let mut add = |key: &str, who: &str, text: &str| {
            out.push((format!("talk.{}.{key}", self.name), who.to_string(), text.to_string()));
        };
        for o in &self.ops {
            match o {
                Op::Line(l) => add(&l.key, &l.who, &l.text),
                Op::Choose { list, .. } => {
                    for c in list {
                        add(&c.key, "choice", &c.text);
                        if let Some(l) = &c.say {
                            add(&l.key, &l.who, &l.text);
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }
    pub fn notes(&self) -> Vec<&str> {
        let mut out = vec![];
        for o in &self.ops {
            if let Op::Choose { list, .. } = o {
                out.extend(list.iter().filter_map(|c| c.tags.get("note").map(String::as_str)));
            }
        }
        out
    }
    pub fn code(&self) -> Vec<(bool, &str, usize)> {
        let mut out = vec![];
        for o in &self.ops {
            match o {
                Op::Run { code, at } => out.push((false, &code[..], *at)),
                Op::Test { code, at, .. } => out.push((true, &code[..], *at)),
                Op::Choose { list, .. } => {
                    out.extend(list.iter().filter_map(|c| Some((true, c.cond.as_deref()?, c.at))));
                }
                _ => {}
            }
        }
        out
    }
    pub fn away(&self) -> Vec<(&str, &str)> {
        let of = |o| match o {
            &Op::Away { ref file, ref node } | &Op::Call { file: Some(ref file), ref node, .. } => {
                Some((&file[..], &node[..]))
            }
            _ => None,
        };
        self.ops.iter().filter_map(of).collect()
    }
    pub fn node(&self, name: &str) -> Result<usize> {
        let have = || self.nodes.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
        ensure!(
            self.nodes.contains_key(name),
            "dialogue/{}.talk has no node '{name}'. Available: {}",
            self.name,
            have()
        );
        Ok(self.nodes[name])
    }
}

#[cfg(test)]
mod tests;
