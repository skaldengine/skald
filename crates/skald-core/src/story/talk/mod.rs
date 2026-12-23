//! Gespräche aus `dialogue/*.talk`: lesbarer Text, hier zu einer flachen Liste von Schritten übersetzt. Weil die Liste
//! flach ist, reicht eine Nummer, um ein Gespräch mitten im Satz zu speichern. Abgespielt wird in `skald/dialogue`.
mod build;
mod line;
mod tree;

use crate::texts::line_key;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::collections::BTreeMap;

/// Ein Schritt. Sprungziele sind Nummern in [`Talk::ops`], ab 1 gezählt wie in Luau
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Op {
    Line(Line),
    /// Luau-Anweisung
    Run {
        code: String,
        at: usize,
    },
    Jump {
        to: usize,
    },
    /// In ein anderes Gespräch: `datei/knoten`
    Away {
        file: String,
        node: String,
    },
    /// Knoten besuchen und zurückkommen
    Call {
        to: usize,
        file: Option<String>,
        node: String,
    },
    Back,
    /// Weiter, wenn die Bedingung stimmt, sonst nach `to`
    Test {
        code: String,
        to: usize,
        at: usize,
    },
    Choose {
        list: Vec<Choice>,
        timer: Option<f32>,
        late: Option<usize>,
        after: usize,
    },
    /// Einer von mehreren Wegen: `random`, `cycle`, `sequence`
    Vary {
        mode: String,
        id: String,
        list: Vec<usize>,
    },
    /// Regieanweisung
    Stage {
        name: String,
        args: Vec<String>,
        at: usize,
    },
    /// Beginn eines Knotens, zählt Besuche
    Node {
        name: String,
    },
    Stop,
}
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Line {
    /// Kennung aus `cast.toml`, leer beim Erzähler
    pub who: String,
    pub text: String,
    /// Schlüssel der Übersetzung und Name der Sprachaufnahme
    pub key: String,
    /// Stimmung und Tonfall aus der Klammer
    pub moods: Vec<String>,
    pub tags: BTreeMap<String, String>,
    pub at: usize,
}
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Choice {
    pub text: String,
    pub key: String,
    /// Was der Spieler wirklich sagt
    pub say: Option<Line>,
    /// Darf man öfter wählen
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
    /// Ändert sich mit dem Text: gespeicherte Stellen passen dann nicht mehr
    pub stamp: String,
}

impl Talk {
    /// `file`: Name ohne Endung, `cast`: bekannte Sprecher
    pub fn parse(file: &str, text: &str, cast: &[String]) -> Result<Self> {
        let nodes = tree::read(text, cast).with_context(|| format!("dialogue/{file}.talk"))?;
        let mut t = build::build(file, &nodes).with_context(|| format!("dialogue/{file}.talk"))?;
        t.stamp = line_key("", text);
        Ok(t)
    }
    /// Alle Texte zum Übersetzen: Schlüssel, Sprecher, Text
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
    /// Notizen neben Antworten
    pub fn notes(&self) -> Vec<&str> {
        let mut out = vec![];
        for o in &self.ops {
            if let Op::Choose { list, .. } = o {
                out.extend(list.iter().filter_map(|c| c.tags.get("note").map(String::as_str)));
            }
        }
        out
    }
    /// Bedingungen (`true`) und Anweisungen (`false`) mit ihrer Zeile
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
    /// Sprünge in andere Dateien: Datei, Knoten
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
