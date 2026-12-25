use crate::text::{Entry, Table};

pub struct Block<'t> {
    pub root: &'t Table,
    pub subs: Vec<&'t Table>,
}
impl<'t> Block<'t> {
    pub fn word(&self) -> &str {
        &self.root.head[0].name
    }
    pub fn entry(&self, key: &str) -> Option<&'t Entry> {
        self.root.entries.iter().find(|e| e.names().eq([key]))
    }
    pub fn all(&self) -> impl Iterator<Item = (&'t Table, &'t Entry)> {
        std::iter::once(self.root).chain(self.subs.iter().copied()).flat_map(|t| t.entries.iter().map(move |e| (t, e)))
    }
    pub fn end(&self) -> usize {
        self.subs.last().unwrap_or(&self.root).end()
    }
}

pub fn blocks(tables: &[Table]) -> Vec<Block<'_>> {
    let mut all: Vec<Block> = vec![];
    for t in tables {
        match t.head.len() {
            1 if t.list => all.push(Block { root: t, subs: vec![] }),
            0 | 1 => {}
            _ => {
                let owner = all.iter_mut().rev().find(|b| b.word() == t.head[0].name);
                if let Some(b) = owner {
                    b.subs.push(t);
                }
            }
        }
    }
    all
}
