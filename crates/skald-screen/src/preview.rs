use crate::{Fault, Kind, Screen, What};
use std::collections::BTreeSet;
use toml::Value;

impl Screen {
    fn each(&self, list: usize) -> Option<&Vec<Value>> {
        let name = self.blocks[list].values.get("each")?.as_str()?;
        let mut at = list;
        while let Some(up) = self.blocks[at].up {
            if self.blocks[up].kind == Kind::List
                && let Some(rows) = self.each(up).and_then(|r| r.iter().find_map(|r| r.get(name)?.as_array()))
            {
                return Some(rows);
            }
            at = up;
        }
        self.preview.as_ref()?.get(name)?.as_array()
    }
    fn knows(&self, block: Option<usize>, name: &str) -> bool {
        let mut at = block;
        while let Some(up) = at.and_then(|i| self.blocks[i].up) {
            if self.blocks[up].kind == Kind::List {
                let has = |rows: &Vec<Value>| rows.iter().any(|r| r.get(name).is_some());
                if name == "item" || name == "index" || self.each(up).is_some_and(has) {
                    return true;
                }
            }
            at = Some(up);
        }
        self.preview.as_ref().is_some_and(|p| p.contains_key(name))
    }
}
pub(crate) fn check(s: &Screen) -> Vec<Fault> {
    let Some(preview) = &s.preview else { return vec![] };
    let have: Vec<&str> = preview.keys().map(String::as_str).collect();
    let have = if have.is_empty() { "nothing".into() } else { have.join(", ") };
    let mut told = BTreeSet::new();
    let mut out = vec![];
    for u in s.uses().into_iter().filter(|u| u.what == What::Value) {
        if s.knows(u.block, &u.name) || !told.insert((u.block, u.name.clone())) {
            continue;
        }
        let of = u.block.map_or("[screen]", |b| s.blocks[b].name.as_str());
        let text = format!("'{of}' takes '{}' from values, and [preview] has only {have}", u.name);
        out.push(Fault { file: s.file.clone(), line: u.line, text });
    }
    for (i, b) in s.blocks.iter().enumerate().filter(|b| b.1.kind == Kind::List) {
        if s.each(i).is_none() && out.iter().all(|f| f.line != b.line_of("each")) {
            let text = format!("'{}' repeats its child for every entry, and what [preview] has is not a list", b.name);
            out.push(Fault { file: s.file.clone(), line: b.line_of("each"), text });
        }
    }
    out
}
