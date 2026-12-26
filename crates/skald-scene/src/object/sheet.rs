use super::{
    At, Components, Fault, Path, Stated, Values,
    block::{Block, Part, Rows},
    closest, look, own,
};
use crate::file::File;
use serde::Deserialize;
use serde_json::Value;
use toml::{
    Spanned,
    de::{DeTable, DeValue, ValueDeserializer},
};

type Given<'t> = Spanned<DeValue<'t>>;

pub(crate) struct Sheet {
    pub(super) root: Option<Block>,
    pub(super) blocks: Vec<Block>,
    pub(super) places: Vec<Rows>,
}
pub(super) fn table_in<'t>(file: &File<'_>, text: &'t str) -> Result<DeTable<'t>, Fault> {
    let wrong = |e: toml::de::Error| {
        let line = file.line(e.span().map_or(0, |s| s.start));
        At { file: file.name.clone(), line }.fault(e.message())
    };
    DeTable::parse(text).map(|t| t.into_inner()).map_err(wrong)
}
impl Sheet {
    pub(crate) fn take(file: &File<'_>, table: &mut DeTable<'_>, known: &Components) -> Result<Self, Fault> {
        let r = Reader { file, known };
        let mut sheet = Self { root: None, blocks: vec![], places: vec![] };
        if let Some((key, value)) = table.remove_entry("root") {
            let at = r.at(key.span().start);
            sheet.root = Some(r.block(table_of("[root]", value, &at)?, at)?);
        }
        for (one, at) in r.list(table, "object")? {
            sheet.blocks.push(r.block(one, at)?);
        }
        for (nr, (one, at)) in r.list(table, "place")?.into_iter().enumerate() {
            sheet.places.push(r.rows(one, at, nr as u32)?);
        }
        Ok(sheet)
    }
}

struct Reader<'t> {
    file: &'t File<'t>,
    known: &'t Components,
}
impl Reader<'_> {
    fn list<'v>(&self, table: &mut DeTable<'v>, name: &str) -> Result<Vec<(DeTable<'v>, At)>, Fault> {
        let Some((key, value)) = table.remove_entry(name) else { return Ok(vec![]) };
        let DeValue::Array(list) = value.into_inner() else {
            let at = self.at(key.span().start);
            return at.fail(format!("write [[{name}]] with two brackets, there can be several"));
        };
        let one = |one: Given<'v>| {
            let at = self.at(one.span().start);
            table_of(&format!("[[{name}]]"), one, &at).map(|table| (table, at))
        };
        list.into_iter().map(one).collect()
    }
    fn rows(&self, mut table: DeTable<'_>, at: At, nr: u32) -> Result<Rows, Fault> {
        table.remove("group");
        let mut word = |key: &str| {
            let Some(value) = table.remove(key) else { return Ok(None) };
            let start = value.span().start;
            text(key, value, &self.at(start)).map(|t| Some((t, self.file.first_row(start))))
        };
        let columns = word("columns")?.map(|c| c.0);
        let (text, first) = word("rows")?.unwrap_or_default();
        Ok(Rows { nr, block: self.block(table, at)?, columns, text, first })
    }
    fn at(&self, start: usize) -> At {
        At { file: self.file.name.clone(), line: self.file.line(start) }
    }
    fn block(&self, table: DeTable<'_>, at: At) -> Result<Block, Fault> {
        let mut block = Block::new(at);
        for (key, value) in table {
            let (key, at) = (key.get_ref().to_string(), self.at(key.span().start));
            match key.as_str() {
                "name" => block.name = Some(path(&text(&key, value, &at)?, &at)?),
                "prefab" => block.prefab = Some((text(&key, value, &at)?, at)),
                "without" => {
                    let DeValue::Array(list) = value.into_inner() else {
                        return at.fail("without has to be a list of names: without = [\"lamp\"]");
                    };
                    for name in list {
                        block.without.push((path(&text(&key, name, &at)?, &at)?, at.clone()));
                    }
                }
                "set" => {
                    for (name, change) in table_of("set", value, &at)? {
                        let at = self.at(name.span().start);
                        let name = path(name.get_ref(), &at)?;
                        let change = table_of(&format!("set.\"{name}\""), change, &at)?;
                        let part = self.part(&name, change)?;
                        block.set.push((name, at, part));
                    }
                }
                _ => self.key(&mut block.part, key, value, at)?,
            }
        }
        Ok(block)
    }
    fn part(&self, name: &Path, table: DeTable<'_>) -> Result<Part, Fault> {
        let mut part = Part::default();
        for (key, value) in table {
            let (key, at) = (key.get_ref().to_string(), self.at(key.span().start));
            match key.as_str() {
                "set" => return at.fail(format!("write the whole path in one place: set.\"{name}/child\"")),
                "name" | "prefab" | "without" => {
                    return at.fail(format!("set.\"{name}\" cannot change '{key}', only the prefab itself can"));
                }
                _ => self.key(&mut part, key, value, at)?,
            }
        }
        Ok(part)
    }
    fn key(&self, part: &mut Part, key: String, value: Given<'_>, at: At) -> Result<(), Fault> {
        if let Some(field) = own().field(&key).or(look().field(&key)) {
            let value = field.read(&key, plain(value, &at)?).map_err(|text| at.fault(text))?;
            part.own.insert(key, Stated { value, at });
            return Ok(());
        }
        let component = match self.known.find(&key) {
            Ok(component) => component,
            Err(_) if self.known.is_open() => {
                part.components.insert(key, untyped(plain(value, &at)?, &at));
                return Ok(());
            }
            Err(_) if !value.get_ref().is_table() && self.is_new(&key) => return at.fail(self.unknown(&key)),
            Err(text) => return at.fail(text),
        };
        let word = self.known.word(component);
        if !value.get_ref().is_table() {
            let stated = component.read_short(plain(value, &at)?, &at)?;
            part.components.insert(word, stated);
            return Ok(());
        }
        let mut stated = Values::new();
        for (key, value) in table_of(&word, value, &at)? {
            let at = self.at(key.span().start);
            stated.insert(key.get_ref().to_string(), component.read(key.get_ref(), plain(value, &at)?, &at)?);
        }
        part.components.insert(word, Some(stated));
        Ok(())
    }
    fn is_new(&self, key: &str) -> bool {
        self.known.iter().all(|c| c.name != key)
    }
    fn unknown(&self, key: &str) -> String {
        let keys = own().fields.iter().chain(&look().fields).map(|f| f.name.as_str());
        let all = keys.chain(["name", "prefab", "set", "without"]).chain(self.known.iter().map(|c| c.name.as_str()));
        match closest(key, all) {
            Some(near) => format!("an object has no key '{key}', did you mean '{near}'?"),
            None => format!("an object has no key '{key}', and there is no component with this name"),
        }
    }
}
pub(super) const BARE: &str = "=";
fn untyped(value: Value, at: &At) -> Option<Values> {
    let stated = |value: Value| Stated { value, at: at.clone() };
    match value {
        Value::Bool(on) => on.then(Values::new),
        Value::Object(all) => Some(all.into_iter().map(|(key, value)| (key, stated(value))).collect()),
        other => Some(Values::from([(BARE.to_string(), stated(other))])),
    }
}
fn table_of<'t>(what: &str, value: Given<'t>, at: &At) -> Result<DeTable<'t>, Fault> {
    match value.into_inner() {
        DeValue::Table(table) => Ok(table),
        _ => at.fail(format!("{what} has to be a table")),
    }
}
fn text(key: &str, value: Given<'_>, at: &At) -> Result<String, Fault> {
    let text = value.get_ref().as_str().map(String::from);
    text.ok_or_else(|| at.fault(format!("{key} has to be a text")))
}
fn path(text: &str, at: &At) -> Result<Path, Fault> {
    Path::new(text).map_err(|text| at.fault(text))
}
fn plain(value: Given<'_>, at: &At) -> Result<Value, Fault> {
    Value::deserialize(ValueDeserializer::from(value)).map_err(|e| at.fault(e.message()))
}
