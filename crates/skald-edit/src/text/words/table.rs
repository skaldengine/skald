//! Texte in TOML, mit den Schlüsseln, an denen sie hängen.
use super::{Word, quoted};
use anyhow::{Result, anyhow};
use toml_edit::{Document, Item, Key, Value};

pub fn words(text: &str, name: &str) -> Result<Vec<Word>> {
    let d = Document::parse(text).map_err(|e| anyhow!("{e}"))?;
    let mut w = Walk { text, name, path: vec![], out: vec![] };
    d.as_table().iter().for_each(|(k, i)| w.item(d.as_table().key(k), k, i));
    w.out.sort_by_key(|w| w.at.start);
    Ok(w.out)
}
struct Walk<'t> {
    text: &'t str,
    name: &'t str,
    path: Vec<String>,
    out: Vec<Word>,
}
impl Walk<'_> {
    fn item(&mut self, key: Option<&Key>, k: &str, i: &Item) {
        if let Some(at) = key.and_then(|k| k.span()) {
            self.out.push(Word { at, text: k.into(), path: self.path.clone(), key: true });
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
    fn value(&mut self, v: &Value) {
        match v {
            Value::String(s) => {
                let Some(at) = v.span() else { return };
                // Luau in einem Text, `eval = "world:load('mill')"`
                if s.value() != self.name {
                    self.out.extend(quoted(&self.text[at.clone()], at.start, self.name));
                }
                self.out.push(Word { at, text: s.value().clone(), path: self.path.clone(), key: false });
            }
            Value::Array(a) => a.iter().for_each(|v| self.value(v)),
            Value::InlineTable(t) => {
                for (k, v) in t.iter() {
                    if let Some(at) = t.key(k).and_then(|k| k.span()) {
                        self.out.push(Word { at, text: k.into(), path: self.path.clone(), key: true });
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
        let v = words(t, "mill").unwrap();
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
        assert!(words("a = ", "x").is_err());
    }
}
