use super::{Word, quoted_all};
use anyhow::{Result, anyhow};
use std::ops::Range;
use toml_edit::{Document, Item, Key, Value};

pub fn words(text: &str, names: &[&str]) -> Result<Vec<Word>> {
    let d = Document::parse(text).map_err(|e| anyhow!("{e}"))?;
    let mut w = Walk { text, names, path: vec![], out: vec![] };
    d.as_table().iter().for_each(|(k, i)| w.item(d.as_table().key(k), k, i));
    w.out.sort_by_key(|w| w.at.start);
    w.out.dedup_by(|a, b| a.at == b.at && a.key && b.key);
    Ok(w.out)
}
struct Walk<'t> {
    text: &'t str,
    names: &'t [&'t str],
    path: Vec<String>,
    out: Vec<Word>,
}
impl Walk<'_> {
    fn item(&mut self, key: Option<&Key>, k: &str, i: &Item) {
        if let Some(at) = key.and_then(|k| k.span()) {
            self.key(at, k);
        }
        self.path.push(k.into());
        match i {
            Item::None => {}
            Item::Value(v) => self.value(v),
            Item::Table(t) => t.iter().for_each(|(k, i)| self.item(t.key(k), k, i)),
            Item::ArrayOfTables(a) => {
                for t in a.iter() {
                    t.iter().for_each(|(k, i)| self.item(t.key(k), k, i));
                }
            }
        }
        self.path.pop();
    }
    fn key(&mut self, at: Range<usize>, k: &str) {
        let mut from = at.start;
        self.out.push(Word::new(at, k, self.path.clone(), true));
        for (n, name) in self.path.iter().enumerate().rev() {
            let Some(before) = self.text[..from].trim_end_matches([' ', '\t']).strip_suffix('.') else { return };
            let before = before.trim_end_matches([' ', '\t']);
            let start = match before.chars().last() {
                Some(q @ ('"' | '\'')) => before[..before.len() - 1].rfind(q),
                _ => before.strip_suffix(name.as_str()).map(str::len),
            };
            let Some(start) = start else { return };
            self.out.push(Word::new(start..before.len(), name, self.path[..n].to_vec(), true));
            from = start;
        }
    }
    fn value(&mut self, v: &Value) {
        match v {
            Value::String(s) => {
                let Some(at) = v.span() else { return };
                if !self.names.contains(&s.value().as_str()) {
                    self.out.extend(quoted_all(&self.text[at.clone()], at.start, self.names));
                }
                self.out.push(Word::new(at, s.value(), self.path.clone(), false));
            }
            Value::Array(a) => a.iter().for_each(|v| self.value(v)),
            Value::InlineTable(t) => {
                for (k, v) in t.iter() {
                    if let Some(at) = t.key(k).and_then(|k| k.span()) {
                        self.key(at, k);
                    }
                    self.path.push(k.into());
                    self.value(v);
                    self.path.pop();
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_keys_and_code_in_a_text() {
        let t = "start = \"mill\"\n[[picture]] # mill\nscene = 'mill'\neval = \"world:load('mill')\"\n\
                 [[entity]]\npaint = { mill = \"mill\" }\nparts.mill.on = true\n";
        let v = words(t, &["mill"]).unwrap();
        let v: Vec<_> =
            v.iter().filter(|w| w.text == "mill").map(|w| (w.path.join("."), w.key, &t[w.at.clone()])).collect();
        let want = [
            ("start", false, "\"mill\""),
            ("picture.scene", false, "'mill'"),
            ("world:load", false, "'mill'"),
            ("entity.paint", true, "mill"),
            ("entity.paint.mill", false, "\"mill\""),
            ("entity.parts", true, "mill"),
        ];
        assert_eq!(v.iter().map(|(a, b, c)| (a.as_str(), *b, *c)).collect::<Vec<_>>(), want);
        assert!(words("a = ", &["x"]).is_err());
    }
    #[test]
    fn a_key_written_twice_with_dots_is_found_twice() {
        let t = "[[object]]\nhorn.loud = 2\nhorn . far = 3\nset.\"a.b\".horn.loud = 1\n";
        let v = words(t, &["horn"]).unwrap();
        let v: Vec<_> = v.iter().filter(|w| w.text == "horn").map(|w| (w.path.join("/"), &t[w.at.clone()])).collect();
        let want = [("object", "horn"), ("object", "horn"), ("object/set/a.b", "horn")];
        assert_eq!(v.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>(), want);
        let t = "[[object]]\n[object.\"horn\".more]\nx = 1\n";
        let v: Vec<_> = words(t, &["horn"]).unwrap().into_iter().filter(|w| w.text == "horn").collect();
        assert_eq!((v.len(), &t[v[0].at.clone()]), (1, "\"horn\""));
    }
}
