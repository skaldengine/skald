use crate::{Kind, default, screen_key};
use std::collections::BTreeMap;
use toml::{Table, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub name: String,
    pub kind: Kind,
    pub values: Table,
    pub line: usize,
    pub up: Option<usize>,
    pub(crate) lines: BTreeMap<String, usize>,
}
impl Block {
    pub fn last(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }
    pub fn get(&self, key: &str) -> Option<Value> {
        self.values.get(key).cloned().or_else(|| default(self.kind, key))
    }
    pub fn line_of(&self, key: &str) -> usize {
        self.lines.get(key).copied().unwrap_or(self.line)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub file: String,
    pub name: String,
    pub head: Table,
    pub preview: Option<Table>,
    pub blocks: Vec<Block>,
    pub(crate) lines: BTreeMap<String, usize>,
    pub(crate) raw: Table,
}
impl Screen {
    pub fn get(&self, key: &str) -> Option<Value> {
        self.head.get(key).cloned().or_else(|| screen_key(key)?.default())
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.blocks.iter().position(|b| b.name == name)
    }
    pub fn children(&self, of: Option<usize>) -> impl Iterator<Item = usize> + '_ {
        self.blocks.iter().enumerate().filter(move |(_, b)| b.up == of).map(|(i, _)| i)
    }
    pub fn below(&self, at: usize) -> Vec<usize> {
        let stem = format!("{}/", self.blocks[at].name);
        let all = self.blocks.iter().enumerate();
        all.filter(|(i, b)| *i == at || b.name.starts_with(&stem)).map(|(i, _)| i).collect()
    }
    pub fn raw(&self) -> &Table {
        &self.raw
    }
}
pub(crate) fn stem(file: &str) -> String {
    let name = file.strip_suffix(".toml").unwrap_or(file).replace('\\', "/");
    let from = name.rfind("screens/").map_or(0, |i| i + "screens/".len());
    name[from..].to_string()
}
