use super::{At, Path, Stated, Values, tidy::merge};
use std::collections::BTreeMap;

#[derive(Clone, Default, Debug)]
pub(super) struct Part {
    pub own: Values,
    pub components: BTreeMap<String, Option<Values>>,
}
impl Part {
    pub fn lay(&mut self, over: Self) {
        lay(&mut self.own, over.own);
        for (word, new) in over.components {
            let Some(new) = new else {
                self.components.insert(word, None);
                continue;
            };
            if let Some(Some(old)) = self.components.get_mut(&word) {
                lay(old, new);
            } else {
                self.components.insert(word, Some(new));
            }
        }
    }
}
fn lay(old: &mut Values, new: Values) {
    for (key, Stated { value, at }) in new {
        if let Some(old) = old.get_mut(&key) {
            merge(&mut old.value, value);
            old.at = at;
        } else {
            old.insert(key, Stated { value, at });
        }
    }
}

#[derive(Clone)]
pub(super) struct Block {
    pub at: At,
    pub name: Option<Path>,
    pub prefab: Option<(String, At)>,
    pub part: Part,
    pub set: Vec<(Path, At, Part)>,
    pub without: Vec<(Path, At)>,
}
impl Block {
    pub fn new(at: At) -> Self {
        Self { at, name: None, prefab: None, part: Part::default(), set: vec![], without: vec![] }
    }
    pub fn changes_at(&self) -> Option<&At> {
        self.set.first().map(|s| &s.1).or(self.without.first().map(|w| &w.1))
    }
}

pub(super) struct Rows {
    pub nr: u32,
    pub block: Block,
    pub columns: Option<String>,
    pub text: String,
    pub first: u32,
}
