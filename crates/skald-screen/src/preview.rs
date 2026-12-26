use crate::{Fault, Is, Kind, Screen, What, key};
use std::collections::BTreeSet;
use toml::{Table, Value};

pub fn sample(is: Is, kind: Option<Kind>, name: &str) -> Value {
    match is {
        Is::Each => Value::Array(vec![Value::Table(Table::new()); 3]),
        Is::Flag => Value::from(false),
        Is::Number if kind == Some(Kind::Bar) => Value::from(0.6),
        Is::Number | Is::Count | Is::Size => Value::from(1),
        Is::Color => Value::from("accent"),
        _ => Value::from(name),
    }
}
fn put(to: &mut Table, lists: &[String], name: &str, value: &Value) -> bool {
    let Some((first, rest)) = lists.split_first() else {
        to.entry(name).or_insert_with(|| value.clone());
        return true;
    };
    let mut done = false;
    for row in to.get_mut(first).and_then(Value::as_array_mut).into_iter().flatten() {
        done |= row.as_table_mut().is_some_and(|row| put(row, rest, name, value));
    }
    done
}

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
    pub fn knows(&self, block: Option<usize>, name: &str) -> bool {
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
    fn lists(&self, block: Option<usize>) -> Vec<String> {
        let mut out = vec![];
        let mut at = block;
        while let Some(up) = at.and_then(|i| self.blocks[i].up) {
            let each = self.blocks[up].values.get("each").and_then(Value::as_str);
            out.extend(each.filter(|_| self.blocks[up].kind == Kind::List).map(String::from));
            at = Some(up);
        }
        out.reverse();
        out
    }
    pub fn samples(&self, words: bool) -> Table {
        let mut all = self.clone();
        for u in self.uses().into_iter().filter(|u| u.what == What::Value) {
            if all.knows(u.block, &u.name) {
                continue;
            }
            let kind = u.block.map(|b| self.blocks[b].kind);
            let is = kind.and_then(|kind| key(kind, u.key)).map_or(Is::Text, |k| k.is);
            let value = sample(is, kind, &u.name);
            if !words && value.as_str() == Some(u.name.as_str()) {
                continue;
            }
            let (lists, to) = (self.lists(u.block), all.preview.get_or_insert_default());
            let _ = (0..=lists.len()).find(|from| put(to, &lists[*from..], &u.name, &value));
        }
        all.preview.unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use crate::read;

    const TEXT: &str = r#"
[[block]]
name = "a"
kind = "column"

[[block]]
name = "a/all"
kind = "list"
each = "things"

[[block]]
name = "a/all/one"
kind = "button"
text = "{title} {index}"
disabled = "{gone}"
on = "take"

[[block]]
name = "a/life"
kind = "bar"
value = "{health}"
"#;
    #[test]
    fn samples_are_all_a_preview_needs() {
        let s = read("screens/a.toml", TEXT).unwrap();
        let all = s.samples(true);
        assert_eq!(all["health"].as_float(), Some(0.6));
        let rows = all["things"].as_array().unwrap();
        assert_eq!((rows.len(), rows[2]["title"].as_str(), rows[0]["gone"].as_bool()), (3, Some("title"), Some(false)));
        let mut file: toml::Table = TEXT.parse().unwrap();
        file.insert("preview".into(), all.into());
        read("screens/a.toml", &file.to_string()).unwrap();
        assert!(s.samples(false)["things"][0].get("title").is_none());
    }
}
